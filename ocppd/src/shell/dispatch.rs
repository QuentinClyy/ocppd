use crate::clients::daemon::greeting;
use crate::clients::hub::{Client, Control};
use crate::csms::address::Csms;
use crate::csms::saved;
use crate::shell::commands::{self, Command, Stations};
use crate::shell::rejection::Rejection;
use ocppd_core::api::event::Event;
use std::path::PathBuf;
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender, unbounded_channel};
use tokio::sync::oneshot;

pub const SHUTDOWN: &str = r#"{"command":"shutdown"}"#;

pub struct Request {
    pub line: String,
    pub client: Client,
}

pub enum Ended {
    Closed,
    Shutdown,
}

pub struct Shell {
    pub events: UnboundedSender<Event>,
    pub control: UnboundedSender<Control>,
    pub requests: UnboundedSender<Request>,
    inbox: UnboundedReceiver<Request>,
}

impl Shell {
    pub fn start() -> Shell {
        let (events, event_inbox) = unbounded_channel();
        let (control, control_inbox) = unbounded_channel();
        tokio::spawn(crate::clients::hub::run(event_inbox, control_inbox));
        let (requests, inbox) = unbounded_channel();
        Shell {
            events,
            control,
            requests,
            inbox,
        }
    }

    pub async fn run(self, csms: Csms, saved: PathBuf) -> Ended {
        let Shell {
            events,
            control,
            requests,
            inbox,
        } = self;
        drop(requests);
        dispatch(csms, saved, events, control, inbox).await
    }
}

async fn dispatch(
    mut csms: Csms,
    saved: PathBuf,
    events: UnboundedSender<Event>,
    control: UnboundedSender<Control>,
    mut requests: UnboundedReceiver<Request>,
) -> Ended {
    let mut stations = Stations::new();
    while let Some(Request { line, client }) = requests.recv().await {
        if line.trim().is_empty() {
            continue;
        }
        let rejections = match commands::parse(&line) {
            Ok(Command::Shutdown) => {
                commands::stop(stations).await;
                return Ended::Shutdown;
            }
            Ok(Command::Spawn(command)) => commands::spawn(&csms, &command, &events, &mut stations),
            Ok(Command::Remove(command)) => commands::remove(&command, &mut stations, &control)
                .await
                .err()
                .into_iter()
                .collect(),
            Ok(Command::Describe(command)) => match commands::describe(&command, &stations) {
                Ok(answer) => {
                    tokio::spawn(forward(answer, client.clone(), command.station));
                    Vec::new()
                }
                Err(rejection) => vec![rejection],
            },
            Ok(Command::SetCsms(command)) => match command.station {
                Some(station) => commands::set_station_csms(&station, command.url, &stations)
                    .err()
                    .into_iter()
                    .collect(),
                None => match saved::save(&saved, &command.url) {
                    Ok(()) => {
                        csms = command.url;
                        let _ = control.send(Control::Greet(greeting(&csms)));
                        Vec::new()
                    }
                    Err(err) => vec![Rejection::new(Some("set_csms"), None, err)],
                },
            },
            Ok(Command::Routed(command)) => commands::route(command, &stations)
                .err()
                .into_iter()
                .collect(),
            Err(rejection) => vec![rejection],
        };
        for rejection in rejections {
            reply(&client, &rejection);
        }
    }
    Ended::Closed
}

async fn forward(answer: oneshot::Receiver<String>, client: Client, station: String) {
    match answer.await {
        Ok(line) => {
            let _ = client.send(line);
        }
        Err(_) => reply(
            &client,
            &Rejection::new(Some("describe"), Some(&station), "station stopped"),
        ),
    }
}

fn reply(client: &Client, rejection: &Rejection) {
    match serde_json::to_string(rejection) {
        Ok(line) => {
            let _ = client.send(line);
        }
        Err(err) => eprintln!("rejection not serializable: {err}"),
    }
}
