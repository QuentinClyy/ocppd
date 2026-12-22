use crate::clients::hub::Client;
use crate::csms::link::now_ms;
use crate::shell::rejection::Rejection;
use serde::Serialize;
use serde_json::{Value, json};

pub struct Ticket {
    client: Option<Client>,
    command: Option<String>,
    station: Option<String>,
    id: Value,
    refusal: Option<String>,
}

impl Ticket {
    pub fn new(
        client: Client,
        command: Option<String>,
        station: Option<String>,
        id: Value,
    ) -> Ticket {
        Ticket {
            client: Some(client),
            command,
            station,
            id,
            refusal: Some("station stopped".into()),
        }
    }

    pub fn settle(mut self, refusal: Option<String>) {
        self.refusal = refusal;
    }

    pub fn discard(mut self) {
        self.client = None;
    }

    pub fn spawned(mut self, spawned: &[String], rejected: Vec<Rejection>) {
        if let Some(client) = self.client.take() {
            let rejected: Vec<Value> = rejected.into_iter().map(Rejection::entry).collect();
            let result = json!({"at": now_ms(), "kind": "spawn_result", "id": self.id,
                "spawned": spawned, "rejected": rejected});
            send(&client, &result);
        }
    }

    pub fn described(mut self, line: &str) {
        let Ok(mut described) = serde_json::from_str::<Value>(line) else {
            return;
        };
        if let Some(client) = self.client.take() {
            described["id"] = self.id.take();
            send(&client, &described);
        }
    }
}

impl Drop for Ticket {
    fn drop(&mut self) {
        let Some(client) = self.client.take() else {
            return;
        };
        let (command, station) = (self.command.as_deref(), self.station.as_deref());
        match self.refusal.take() {
            Some(reason) => {
                let mut rejected = json!(Rejection::new(command, station, reason));
                rejected["id"] = self.id.take();
                send(&client, &rejected);
            }
            None => {
                let mut accepted = json!({"at": now_ms(), "kind": "command_accepted",
                    "command": command, "id": self.id});
                if let Some(station) = station {
                    accepted["station"] = station.into();
                }
                send(&client, &accepted);
            }
        }
    }
}

pub fn send(client: &Client, line: &impl Serialize) {
    match serde_json::to_string(line) {
        Ok(line) => {
            let _ = client.send(line);
        }
        Err(err) => eprintln!("reply not serializable: {err}"),
    }
}
