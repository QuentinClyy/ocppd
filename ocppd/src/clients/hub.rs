use crate::clients::snapshot::Snapshot;
use ocppd_core::api::event::Event;
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender};
use tokio::sync::oneshot;

pub type Client = UnboundedSender<String>;

pub enum Control {
    Attach(Client),
    Greet(String),
    Forget(String, oneshot::Sender<()>),
}

pub async fn run(mut events: UnboundedReceiver<Event>, mut control: UnboundedReceiver<Control>) {
    let mut snapshot = Snapshot::default();
    let mut clients: Vec<Client> = Vec::new();
    let mut greeting: Option<String> = None;
    loop {
        tokio::select! {
            Some(event) = events.recv() => publish(&mut snapshot, &mut clients, &event),
            Some(message) = control.recv() => match message {
                Control::Attach(client) => {
                    let mut lines = greeting.iter().cloned().chain(snapshot.lines());
                    if lines.all(|line| client.send(line).is_ok()) {
                        clients.push(client);
                    }
                }
                Control::Greet(line) => {
                    clients.retain(|client| client.send(line.clone()).is_ok());
                    greeting = Some(line);
                }
                Control::Forget(station, done) => {
                    while let Ok(event) = events.try_recv() {
                        publish(&mut snapshot, &mut clients, &event);
                    }
                    snapshot.forget(&station);
                    let _ = done.send(());
                }
            },
            else => return,
        }
    }
}

fn publish(snapshot: &mut Snapshot, clients: &mut Vec<Client>, event: &Event) {
    let line = match serde_json::to_string(event) {
        Ok(line) => line,
        Err(err) => {
            eprintln!("event not serializable: {err}");
            return;
        }
    };
    snapshot.apply(&line);
    clients.retain(|client| client.send(line.clone()).is_ok());
}

#[cfg(test)]
#[path = "hub.test.rs"]
mod tests;
