use crate::clients::publisher::Line;
use tokio::sync::broadcast;
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender, unbounded_channel};

pub enum Outgoing {
    Line(String),
    Wire(Option<broadcast::Receiver<Line>>),
}

#[derive(Clone)]
pub struct Client(UnboundedSender<Outgoing>);

impl Client {
    pub fn new() -> (Client, UnboundedReceiver<Outgoing>) {
        let (outbox, receiver) = unbounded_channel();
        (Client(outbox), receiver)
    }

    pub fn send(&self, line: String) -> bool {
        self.0.send(Outgoing::Line(line)).is_ok()
    }

    pub fn log_wire(&self, wire: Option<broadcast::Receiver<Line>>) {
        let _ = self.0.send(Outgoing::Wire(wire));
    }
}
