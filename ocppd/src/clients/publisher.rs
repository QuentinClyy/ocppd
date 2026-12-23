use ocppd_core::api::event::Event;
use serde::Serialize;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use tokio::sync::broadcast;
use tokio::sync::mpsc::error::TrySendError;
use tokio::sync::mpsc::{Receiver, Sender, channel};

const EVENT_QUEUE: usize = 1_000_000;
const WIRE_BACKLOG: usize = 1_024;

pub type Line = Arc<str>;

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Direction {
    In,
    Out,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "kind", rename = "wire")]
pub struct Wire {
    pub station: String,
    pub at: u64,
    pub direction: Direction,
    pub frame: String,
}

#[derive(Debug, PartialEq)]
pub enum Published {
    Event(Event),
    Skipped(u64),
}

#[derive(Clone)]
pub struct Publisher {
    events: Sender<Published>,
    skipped: Arc<AtomicU64>,
    wire: broadcast::Sender<Line>,
}

impl Publisher {
    pub fn new() -> (Publisher, Receiver<Published>) {
        Publisher::queued(EVENT_QUEUE)
    }

    fn queued(capacity: usize) -> (Publisher, Receiver<Published>) {
        let (events, inbox) = channel(capacity);
        let (wire, _) = broadcast::channel(WIRE_BACKLOG);
        let skipped = Arc::new(AtomicU64::new(0));
        (
            Publisher {
                events,
                skipped,
                wire,
            },
            inbox,
        )
    }

    pub fn subscribe_wire(&self) -> broadcast::Receiver<Line> {
        self.wire.subscribe()
    }

    pub fn event(&self, event: Event) {
        let skipped = self.skipped.swap(0, Ordering::Relaxed);
        if skipped > 0 && !self.queue(Published::Skipped(skipped)) {
            self.skipped.fetch_add(skipped + 1, Ordering::Relaxed);
            return;
        }
        if !self.queue(Published::Event(event)) {
            self.skipped.fetch_add(1, Ordering::Relaxed);
        }
    }

    fn queue(&self, published: Published) -> bool {
        match self.events.try_send(published) {
            Err(TrySendError::Full(_)) => false,
            Err(TrySendError::Closed(_)) => {
                eprintln!("event dropped: hub stopped");
                true
            }
            Ok(()) => true,
        }
    }

    pub fn wire(&self, station: &str, at: u64, direction: Direction, frame: &str) {
        if self.wire.receiver_count() == 0 {
            return;
        }
        let wire = Wire {
            station: station.to_owned(),
            at,
            direction,
            frame: frame.to_owned(),
        };
        if let Some(line) = line(&wire) {
            let _ = self.wire.send(line);
        }
    }
}

pub fn line(value: &impl Serialize) -> Option<Line> {
    match serde_json::to_string(value) {
        Ok(mut text) => {
            text.push('\n');
            Some(text.into())
        }
        Err(err) => {
            eprintln!("line not serializable: {err}");
            None
        }
    }
}

#[cfg(test)]
#[path = "publisher.test.rs"]
mod tests;
