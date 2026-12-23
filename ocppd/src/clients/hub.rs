use crate::clients::publisher::{Line, line};
use crate::clients::snapshot::Snapshot;
use ocppd_core::api::event::Event;
use tokio::sync::broadcast;
use tokio::sync::mpsc::UnboundedReceiver;
use tokio::sync::oneshot;

const EVENT_BACKLOG: usize = 4_096;

pub type Attached = (Vec<String>, broadcast::Receiver<Line>);

pub enum Control {
    Attach(oneshot::Sender<Attached>),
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
                Control::Attach(reply) => {
                    let lines = greeting.iter().cloned().chain(snapshot.lines()).collect();
                    let _ = reply.send((lines, feed.subscribe()));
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
