use crate::clients::client::{Client, Outgoing};
use crate::clients::hub::Control;
use crate::clients::publisher::{Line, line};
use crate::csms::link::now_ms;
use futures_util::FutureExt;
use serde_json::json;
use tokio::sync::broadcast::Receiver;
use tokio::sync::broadcast::error::RecvError;
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender};
use tokio::sync::oneshot;

pub const OUTBOX_BACKLOG: usize = 10_000;
const SNAPSHOT_BATCH: usize = 256;
const WRITE_BATCH_BYTES: usize = 64 * 1024;

pub struct Feed {
    snapshot: std::vec::IntoIter<String>,
    outbox: Option<UnboundedReceiver<Outgoing>>,
    events: Receiver<Line>,
    wire: Option<Receiver<Line>>,
    ended: bool,
}

pub async fn attach(control: &UnboundedSender<Control>) -> Option<(Client, Feed)> {
    let (client, outbox) = Client::new();
    let (reply, attached) = oneshot::channel();
    control.send(Control::Attach(reply)).ok()?;
    let (snapshot, events) = attached.await.ok()?;
    let feed = Feed {
        snapshot: snapshot.into_iter(),
        outbox: Some(outbox),
        events,
        wire: None,
        ended: false,
    };
    Some((client, feed))
}

impl Feed {
    pub async fn next_batch(&mut self) -> Option<String> {
        if self.ended {
            return None;
        }
        let mut batch = String::from(&*self.next().await?);
        while batch.len() < WRITE_BATCH_BYTES {
            match self.next().now_or_never() {
                Some(Some(line)) => batch.push_str(&line),
                Some(None) => {
                    self.ended = true;
                    break;
                }
                None => break,
            }
        }
        Some(batch)
    }

    pub async fn next(&mut self) -> Option<Line> {
        let mut batch = String::new();
        for line in self.snapshot.by_ref().take(SNAPSHOT_BATCH) {
            batch.push_str(&line);
            batch.push('\n');
        }
        if !batch.is_empty() {
            return Some(batch.into());
        }
        loop {
            tokio::select! {
                biased;
                outgoing = next_outgoing(&mut self.outbox) => match outgoing {
                    Some(Outgoing::Line(mut text)) => {
                        if self.outbox.as_ref().is_some_and(|outbox| outbox.len() > OUTBOX_BACKLOG) {
                            eprintln!("client too slow, disconnected");
                            return None;
                        }
                        text.push('\n');
                        return Some(text.into());
                    }
                    Some(Outgoing::Wire(wire)) => self.wire = wire,
                    None => self.outbox = None,
                },
                event = self.events.recv() => match event {
                    Ok(line) => return Some(line),
                    Err(RecvError::Lagged(_)) => {
                        eprintln!("client too slow, disconnected");
                        return None;
                    }
                    Err(RecvError::Closed) => return None,
                },
                wire = next_wire(&mut self.wire) => match wire {
                    Ok(line) => return Some(line),
                    Err(RecvError::Lagged(count)) => {
                        if let Some(line) = line(&json!({"kind": "wire_skipped", "at": now_ms(), "count": count})) {
                            return Some(line);
                        }
                    }
                    Err(RecvError::Closed) => self.wire = None,
                },
            }
        }
    }
}

async fn next_outgoing(outbox: &mut Option<UnboundedReceiver<Outgoing>>) -> Option<Outgoing> {
    match outbox {
        Some(receiver) => receiver.recv().await,
        None => std::future::pending().await,
    }
}

async fn next_wire(wire: &mut Option<Receiver<Line>>) -> Result<Line, RecvError> {
    match wire {
        Some(receiver) => receiver.recv().await,
        None => std::future::pending().await,
    }
}

#[cfg(test)]
#[path = "feed.test.rs"]
mod tests;
