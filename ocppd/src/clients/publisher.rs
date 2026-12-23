use ocppd_core::api::event::Event;
use serde::Serialize;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender, unbounded_channel};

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

pub enum Published {
    Event(Event),
    Wire(Wire),
}

#[derive(Clone)]
pub struct Publisher {
    lines: UnboundedSender<Published>,
    wire_logged: Arc<AtomicBool>,
}

impl Publisher {
    pub fn new() -> (Publisher, UnboundedReceiver<Published>) {
        let (lines, inbox) = unbounded_channel();
        let wire_logged = Arc::new(AtomicBool::new(false));
        (Publisher { lines, wire_logged }, inbox)
    }

    pub fn wire_logged(&self) -> Arc<AtomicBool> {
        self.wire_logged.clone()
    }

    pub fn event(&self, event: Event) {
        if self.lines.send(Published::Event(event)).is_err() {
            eprintln!("event dropped: hub stopped");
        }
    }

    pub fn wire(&self, station: &str, at: u64, direction: Direction, frame: &str) {
        if !self.wire_logged.load(Ordering::Relaxed) {
            return;
        }
        let wire = Wire {
            station: station.to_owned(),
            at,
            direction,
            frame: frame.to_owned(),
        };
        let _ = self.lines.send(Published::Wire(wire));
    }
}

#[cfg(test)]
#[path = "publisher.test.rs"]
mod tests;
