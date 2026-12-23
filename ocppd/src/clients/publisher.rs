use ocppd_core::api::event::Event;
use serde::Serialize;
use std::sync::Arc;
use tokio::sync::broadcast;
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender, unbounded_channel};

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

#[derive(Clone)]
pub struct Publisher {
    events: UnboundedSender<Event>,
    wire: broadcast::Sender<Line>,
}

impl Publisher {
    pub fn new() -> (Publisher, UnboundedReceiver<Event>) {
        let (events, inbox) = unbounded_channel();
        let (wire, _) = broadcast::channel(WIRE_BACKLOG);
        (Publisher { events, wire }, inbox)
    }

    pub fn subscribe_wire(&self) -> broadcast::Receiver<Line> {
        self.wire.subscribe()
    }

    pub fn event(&self, event: Event) {
        if self.events.send(event).is_err() {
            eprintln!("event dropped: hub stopped");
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
