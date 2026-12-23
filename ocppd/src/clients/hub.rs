use crate::clients::client::Client;
use crate::clients::publisher::{Line, line};
use crate::clients::snapshot::Snapshot;
use ocppd_core::api::event::Event;
use tokio::sync::broadcast;
use tokio::sync::mpsc::UnboundedReceiver;
use tokio::sync::oneshot;

const EVENT_BACKLOG: usize = 4_096;

pub enum Control {
    Attach(Client, oneshot::Sender<broadcast::Receiver<Line>>),
    Greet(String),
    Forget(String, oneshot::Sender<()>),
}

pub async fn run(mut events: UnboundedReceiver<Event>, mut control: UnboundedReceiver<Control>) {
    let (feed, _) = broadcast::channel(EVENT_BACKLOG);
    let mut snapshot = Snapshot::default();
    let mut greeting: Option<String> = None;
    loop {
        tokio::select! {
            Some(event) = events.recv() => publish(&mut snapshot, &feed, &event),
            Some(message) = control.recv() => match message {
                Control::Attach(client, reply) => {
                    let mut lines = greeting.iter().cloned().chain(snapshot.lines());
                    if lines.all(|line| client.send(line)) {
                        let _ = reply.send(feed.subscribe());
                    }
                }
                Control::Greet(text) => {
                    let _ = feed.send(format!("{text}\n").into());
                    greeting = Some(text);
                }
                Control::Forget(station, done) => {
                    while let Ok(event) = events.try_recv() {
                        publish(&mut snapshot, &feed, &event);
                    }
                    snapshot.forget(&station);
                    let _ = done.send(());
                }
            },
            else => return,
        }
    }
}

fn publish(snapshot: &mut Snapshot, feed: &broadcast::Sender<Line>, event: &Event) {
    let Some(line) = line(event) else {
        return;
    };
    snapshot.apply(line.trim_end());
    let _ = feed.send(line);
}

#[cfg(test)]
#[path = "hub.test.rs"]
mod tests;
