use crate::clients::hub::Control;
use crate::clients::publisher::Publisher;
use crate::csms::address::Csms;
use crate::csms::link::{self, Order};
use crate::csms::protocol::{Protocol, Version};
use crate::shell::identity::Identities;
use crate::shell::model::Model;
use crate::shell::rejection::Rejection;
use crate::shell::reply::Ticket;
use ocppd_core::api::intent::Intent;
use serde::Deserialize;
use serde_json::Value;
use std::collections::{BTreeMap, HashMap};
use std::time::Duration;
use tokio::sync::mpsc::{UnboundedSender, unbounded_channel};
use tokio::sync::oneshot;
use tokio::task::JoinHandle;
use tokio::time::{Instant, timeout_at};

const STOP_WITHIN: Duration = Duration::from_secs(5);

#[derive(Deserialize)]
pub struct Spawn {
    #[serde(flatten)]
    identities: Identities,
    #[serde(default = "jitter_by_default")]
    jitter: bool,
    #[serde(default = "connect_by_default")]
    connect: bool,
    #[serde(default)]
    configuration: BTreeMap<String, String>,
    #[serde(default)]
    ocpp: Version,
    csms: Option<Csms>,
    #[serde(flatten)]
    model: Model,
}

fn jitter_by_default() -> bool {
    true
}

fn connect_by_default() -> bool {
    true
}

fn refusal_hint(key: &str) -> &'static str {
    match key {
        "AuthorizationKey" => {
            ": needs 16-20 bytes as hex; use \"password\" for a plain-text password"
        }
        _ => "",
    }
}

#[derive(Deserialize)]
pub struct Routed {
    #[serde(skip)]
    name: String,
    station: String,
    #[serde(flatten)]
    intent: Intent,
}

#[derive(Deserialize)]
pub struct Remove {
    pub station: String,
}

#[derive(Deserialize)]
pub struct SetCsms {
    pub station: String,
    pub url: Csms,
}

#[derive(Deserialize)]
pub struct SetDefaultCsms {
    pub url: Csms,
}

#[derive(Deserialize)]
pub struct WireLog {
    pub on: bool,
}

#[derive(Deserialize)]
pub struct Describe {
    pub station: String,
}

pub enum Command {
    Shutdown,
    Spawn(Spawn),
    Remove(Remove),
    Describe(Describe),
    SetCsms(SetCsms),
    SetDefaultCsms(SetDefaultCsms),
    WireLog(WireLog),
    Routed(Routed),
}

pub struct Running {
    orders: UnboundedSender<Order>,
    task: JoinHandle<()>,
}

pub type Stations = HashMap<String, Running>;

pub struct Parsed {
    pub id: Option<Value>,
    pub name: Option<String>,
    pub station: Option<String>,
    pub command: Result<Command, Rejection>,
}

pub struct Spawned {
    pub spawned: Vec<String>,
    pub rejected: Vec<Rejection>,
}

pub fn parse(line: &str) -> Parsed {
    let value: Value = match serde_json::from_str(line) {
        Ok(value) => value,
        Err(err) => {
            return Parsed {
                id: None,
                name: None,
                station: None,
                command: Err(Rejection::new(None, None, err.to_string())),
            };
        }
    };
    let id = value.get("id").cloned();
    let name = value["command"].as_str().map(str::to_owned);
    let station = value["station"].as_str().map(str::to_owned);
    let command = decode(value, name.as_deref(), station.as_deref());
    Parsed {
        id,
        name,
        station,
        command,
    }
}

fn decode(value: Value, name: Option<&str>, station: Option<&str>) -> Result<Command, Rejection> {
    let command = match name {
        Some("shutdown") => Ok(Command::Shutdown),
        Some("spawn") => serde_json::from_value(value).map(Command::Spawn),
        Some("remove") => serde_json::from_value(value).map(Command::Remove),
        Some("describe") => serde_json::from_value(value).map(Command::Describe),
        Some("set_csms") => serde_json::from_value(value).map(Command::SetCsms),
        Some("set_default_csms") => serde_json::from_value(value).map(Command::SetDefaultCsms),
        Some("wire_log") => serde_json::from_value(value).map(Command::WireLog),
        _ => serde_json::from_value(value).map(|routed: Routed| {
            Command::Routed(Routed {
                name: name.unwrap_or_default().to_owned(),
                ..routed
            })
        }),
    };
    command.map_err(|err| Rejection::new(name, station, err.to_string()))
}

pub async fn remove(
    command: &Remove,
    stations: &mut Stations,
    control: &UnboundedSender<Control>,
) -> Result<(), Rejection> {
    let running = stations
        .remove(&command.station)
        .ok_or_else(|| Rejection::new(Some("remove"), Some(&command.station), "unknown station"))?;
    running.task.abort();
    let _ = running.task.await;
    let (done, forgotten) = oneshot::channel();
    if control
        .send(Control::Forget(command.station.clone(), done))
        .is_ok()
    {
        let _ = forgotten.await;
    }
    Ok(())
}

pub fn route(
    command: Routed,
    stations: &Stations,
    ticket: &mut Option<Ticket>,
) -> Result<(), Rejection> {
    let orders = orders(stations, &command.name, &command.station)?;
    let _ = orders.send(Order::Intent(command.intent, ticket.take()));
    Ok(())
}

pub fn set_station_csms(
    station: &str,
    csms: Csms,
    stations: &Stations,
    ticket: &mut Option<Ticket>,
) -> Result<(), Rejection> {
    let orders = orders(stations, "set_csms", station)?;
    let _ = orders.send(Order::SetCsms(csms, ticket.take()));
    Ok(())
}

fn orders<'a>(
    stations: &'a Stations,
    command: &str,
    station: &str,
) -> Result<&'a UnboundedSender<Order>, Rejection> {
    let reject = |reason| Rejection::new(Some(command), Some(station), reason);
    let Some(Running { orders, .. }) = stations.get(station) else {
        return Err(reject("unknown station"));
    };
    match orders.is_closed() {
        true => Err(reject("station stopped")),
        false => Ok(orders),
    }
}

pub fn describe(
    command: &Describe,
    stations: &Stations,
) -> Result<oneshot::Receiver<String>, Rejection> {
    let reject = |reason| Rejection::new(Some("describe"), Some(&command.station), reason);
    let Some(Running { orders, .. }) = stations.get(&command.station) else {
        return Err(reject("unknown station"));
    };
    let (reply, answer) = oneshot::channel();
    orders
        .send(Order::Describe(reply))
        .map_err(|_| reject("station stopped"))?;
    Ok(answer)
}

pub fn spawn(
    csms: &Csms,
    command: &Spawn,
    events: &Publisher,
    stations: &mut Stations,
) -> Result<Spawned, Rejection> {
    let identities = command
        .identities
        .list()
        .map_err(|err| Rejection::new(Some("spawn"), None, err))?;
    let csms = command.csms.as_ref().unwrap_or(csms);
    if csms.is_empty() {
        let reason = "no csms address yet: set one with S in ocppd-tui, --csms or set_default_csms";
        return Err(Rejection::new(Some("spawn"), None, reason));
    }
    let mut rejections = Vec::new();
    let mut spawned = Vec::new();
    for identity in identities {
        let id = identity.id;
        let reject = |reason: String| Rejection::new(Some("spawn"), Some(&id), reason);
        if stations.contains_key(&id) {
            rejections.push(reject("already exists".into()));
            continue;
        }
        let station = match command.model.station(&id, command.jitter) {
            Ok(station) => station,
            Err(err) => {
                rejections.push(reject(err.into()));
                continue;
            }
        };
        let profile_key = match command.ocpp {
            Version::V16 => "SecurityProfile",
            Version::V201 => "SecurityCtrlr.SecurityProfile",
        };
        match Protocol::new(command.ocpp, station) {
            Ok(mut protocol) => {
                let refused = command
                    .configuration
                    .iter()
                    .find(|(key, value)| !protocol.configure(key, value));
                if let Some((key, _)) = refused {
                    rejections.push(reject(format!("{key} refused{}", refusal_hint(key))));
                    continue;
                }
                let password = identity.password.as_deref();
                if password.is_some_and(|password| !protocol.set_basic_auth_password(password)) {
                    rejections.push(reject("password refused".into()));
                    continue;
                }
                if password.is_some() && !command.configuration.contains_key(profile_key) {
                    let profile = if csms.url().starts_with("wss://") {
                        "2"
                    } else {
                        "1"
                    };
                    protocol.configure(profile_key, profile);
                }
                if !protocol.set_csms_url(csms.url()) {
                    rejections.push(reject("csms url too long".into()));
                    continue;
                }
                let (orders, receiver) = unbounded_channel();
                let link = link::run(
                    protocol,
                    csms.clone(),
                    events.clone(),
                    receiver,
                    command.connect,
                );
                let task = tokio::spawn(link);
                spawned.push(id.clone());
                stations.insert(id, Running { orders, task });
            }
            Err(err) => rejections.push(reject(err.to_string())),
        }
    }
    Ok(Spawned {
        spawned,
        rejected: rejections,
    })
}

pub async fn stop(stations: Stations) {
    let deadline = Instant::now() + STOP_WITHIN;
    let mut tasks = Vec::new();
    for running in stations.into_values() {
        let _ = running.orders.send(Order::Intent(Intent::Shutdown, None));
        tasks.push(running.task);
    }
    for mut task in tasks {
        if timeout_at(deadline, &mut task).await.is_err() {
            task.abort();
        }
    }
}
