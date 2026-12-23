use crate::clients::daemon::greeting;
use crate::clients::hub::{Client, Control};
use crate::clients::publisher::Publisher;
use crate::csms::address::Csms;
use crate::csms::saved;
use crate::shell::commands::{self, Command, Stations};
use crate::shell::rejection::Rejection;
use crate::shell::reply::{Ticket, send};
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
    pub events: Publisher,
    pub control: UnboundedSender<Control>,
    pub requests: UnboundedSender<Request>,
    inbox: UnboundedReceiver<Request>,
}

impl Shell {
    pub fn start() -> Shell {
        let (events, published) = Publisher::new();
        let (control, control_inbox) = unbounded_channel();
        let wire_logged = events.wire_logged();
        tokio::spawn(crate::clients::hub::run(
            published,
            control_inbox,
            wire_logged,
        ));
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
    events: Publisher,
    control: UnboundedSender<Control>,
    mut requests: UnboundedReceiver<Request>,
) -> Ended {
    let mut stations = Stations::new();
    while let Some(Request { line, client }) = requests.recv().await {
        if line.trim().is_empty() {
            continue;
        }
        let parsed = commands::parse(&line);
        let (name, station) = (parsed.name, parsed.station);
        let mut ticket = parsed
            .id
            .map(|id| Ticket::new(client.clone(), name, station, id));
        let outcome = match parsed.command {
            Ok(Command::Shutdown) => {
                if let Some(ticket) = ticket {
                    ticket.discard();
                }
                commands::stop(stations).await;
                return Ended::Shutdown;
            }
            Ok(Command::Spawn(command)) => commands::spawn(&csms, &command, &events, &mut stations)
                .map(|result| match ticket.take() {
                    Some(ticket) => ticket.spawned(&result.spawned, result.rejected),
                    None => result
                        .rejected
                        .iter()
                        .for_each(|rejection| send(&client, rejection)),
                }),
            Ok(Command::Remove(command)) => {
                commands::remove(&command, &mut stations, &control).await
            }
            Ok(Command::Describe(command)) => {
                commands::describe(&command, &stations).map(|answer| {
                    let ticket = ticket.take();
                    tokio::spawn(forward(answer, client.clone(), command.station, ticket));
                })
            }
            Ok(Command::SetCsms(command)) => match command.station {
                Some(station) => {
                    commands::set_station_csms(&station, command.url, &stations, &mut ticket)
                }
                None => saved::save(&saved, &command.url)
                    .map(|()| {
                        csms = command.url;
                        let _ = control.send(Control::Greet(greeting(&csms)));
                    })
                    .map_err(|err| Rejection::new(Some("set_csms"), None, err)),
            },
            Ok(Command::WireLog(command)) => control
                .send(Control::WireLog(client.clone(), command.on))
                .map_err(|_| Rejection::new(Some("wire_log"), None, "hub stopped")),
            Ok(Command::Routed(command)) => commands::route(command, &stations, &mut ticket),
            Err(rejection) => Err(rejection),
        };
        match (ticket, outcome) {
            (Some(ticket), outcome) => ticket.settle(outcome.err().map(Rejection::reason)),
            (None, Err(rejection)) => send(&client, &rejection),
            (None, Ok(())) => {}
        }
    }
    Ended::Closed
}

async fn forward(
    answer: oneshot::Receiver<String>,
    client: Client,
    station: String,
    ticket: Option<Ticket>,
) {
    match (answer.await, ticket) {
        (Ok(line), Some(ticket)) => ticket.described(&line),
        (Ok(line), None) => {
            let _ = client.send(line);
        }
        (Err(_), Some(ticket)) => ticket.settle(Some("station stopped".into())),
        (Err(_), None) => send(
            &client,
            &Rejection::new(Some("describe"), Some(&station), "station stopped"),
        ),
    }
}
