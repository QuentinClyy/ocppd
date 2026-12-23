use crate::clients::publisher::{Line, Published, line};
use crate::clients::snapshot::Snapshot;
use crate::csms::link::now_ms;
use serde_json::json;
use tokio::sync::broadcast;
use tokio::sync::mpsc::{Receiver, UnboundedReceiver};
use tokio::sync::oneshot;

const EVENT_BACKLOG: usize = 4_096;

pub type Attached = (Vec<String>, broadcast::Receiver<Line>);

pub enum Control {
    Attach(oneshot::Sender<Attached>),
    Greet(String),
    Forget(String, oneshot::Sender<()>),
}

pub async fn run(mut events: Receiver<Published>, mut control: UnboundedReceiver<Control>) {
    let (feed, _) = broadcast::channel(EVENT_BACKLOG);
    let mut snapshot = Snapshot::default();
    let mut greeting: Option<String> = None;
    loop {
        tokio::select! {
            Some(published) = events.recv() => publish(&mut snapshot, &feed, published),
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
                    while let Ok(published) = events.try_recv() {
                        publish(&mut snapshot, &feed, published);
                    }
                    snapshot.forget(&station);
                    let _ = done.send(());
                }
            },
            else => return,
        }
    }
}

fn publish(snapshot: &mut Snapshot, feed: &broadcast::Sender<Line>, published: Published) {
    let line = match published {
        Published::Event(event) => line(&event),
        Published::Skipped(count) => {
            line(&json!({"kind": "events_skipped", "at": now_ms(), "count": count}))
        }
    };
    let Some(line) = line else {
        return;
    };
    snapshot.apply(line.trim_end());
    let _ = feed.send(line);
}

#[cfg(test)]
#[path = "hub.test.rs"]
mod tests;
