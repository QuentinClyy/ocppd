use crate::clients::publisher::Published;
use crate::clients::snapshot::Snapshot;
use serde::Serialize;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender};
use tokio::sync::oneshot;

pub type Client = UnboundedSender<String>;

pub enum Control {
    Attach(Client),
    Greet(String),
    Forget(String, oneshot::Sender<()>),
    WireLog(Client, bool),
}

struct Attached {
    client: Client,
    logs_wire: bool,
}

pub async fn run(
    mut published: UnboundedReceiver<Published>,
    mut control: UnboundedReceiver<Control>,
    wire_logged: Arc<AtomicBool>,
) {
    let mut snapshot = Snapshot::default();
    let mut clients: Vec<Attached> = Vec::new();
    let mut greeting: Option<String> = None;
    loop {
        tokio::select! {
            Some(line) = published.recv() => publish(&mut snapshot, &mut clients, line),
            Some(message) = control.recv() => match message {
                Control::Attach(client) => {
                    let mut lines = greeting.iter().cloned().chain(snapshot.lines());
                    if lines.all(|line| client.send(line).is_ok()) {
                        clients.push(Attached { client, logs_wire: false });
                    }
                }
                Control::Greet(line) => {
                    clients.retain(|attached| attached.client.send(line.clone()).is_ok());
                    greeting = Some(line);
                }
                Control::Forget(station, done) => {
                    while let Ok(line) = published.try_recv() {
                        publish(&mut snapshot, &mut clients, line);
                    }
                    snapshot.forget(&station);
                    let _ = done.send(());
                }
                Control::WireLog(client, on) => clients
                    .iter_mut()
                    .filter(|attached| attached.client.same_channel(&client))
                    .for_each(|attached| attached.logs_wire = on),
            },
            else => return,
        }
        let logged = clients.iter().any(|attached| attached.logs_wire);
        wire_logged.store(logged, Ordering::Relaxed);
    }
}

fn publish(snapshot: &mut Snapshot, clients: &mut Vec<Attached>, published: Published) {
    match published {
        Published::Event(event) => {
            let Some(line) = serialized(&event) else {
                return;
            };
            snapshot.apply(&line);
            clients.retain(|attached| attached.client.send(line.clone()).is_ok());
        }
        Published::Wire(wire) => {
            let Some(line) = serialized(&wire) else {
                return;
            };
            clients.retain(|attached| {
                !attached.logs_wire || attached.client.send(line.clone()).is_ok()
            });
        }
    }
}

fn serialized(line: &impl Serialize) -> Option<String> {
    match serde_json::to_string(line) {
        Ok(line) => Some(line),
        Err(err) => {
            eprintln!("event not serializable: {err}");
            None
        }
    }
}

#[cfg(test)]
#[path = "hub.test.rs"]
mod tests;
