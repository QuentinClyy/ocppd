use super::*;
use crate::clients::publisher::{Direction, Publisher};
use ocppd_core::api::event::{Event, Kind, LinkEvent};
use ocppd_core::protocol::v16::event::EventKind;
use tokio::sync::mpsc::unbounded_channel;
use tokio::sync::oneshot;

fn connected(station: &str, at: u64) -> Event {
    Event {
        station: station.into(),
        at,
        kind: Kind::V16(EventKind::Link(LinkEvent::Connected)),
    }
}

fn drain(lines: &mut UnboundedReceiver<String>) -> Vec<String> {
    let mut drained = Vec::new();
    while let Ok(line) = lines.try_recv() {
        drained.push(line);
    }
    drained
}

struct Hub {
    events: Publisher,
    control: UnboundedSender<Control>,
}

fn hub() -> Hub {
    let (events, published) = Publisher::new();
    let (control, control_inbox) = unbounded_channel();
    tokio::spawn(run(published, control_inbox, events.wire_logged()));
    Hub { events, control }
}

const HEARTBEAT: &str = r#"[2,"1","Heartbeat",{}]"#;

fn log_wire(hub: &Hub, on: bool) -> UnboundedReceiver<String> {
    let (client, lines) = unbounded_channel();
    hub.control.send(Control::Attach(client.clone())).unwrap();
    hub.control.send(Control::WireLog(client, on)).unwrap();
    lines
}

fn wire_logged(hub: &Hub) -> bool {
    hub.events.wire_logged().load(Ordering::Relaxed)
}

async fn settle() {
    for _ in 0..10 {
        tokio::task::yield_now().await;
    }
}

async fn forget(hub: &Hub, station: &str) {
    let (done, forgotten) = oneshot::channel();
    hub.control
        .send(Control::Forget(station.into(), done))
        .unwrap();
    forgotten.await.unwrap();
}

fn attach(hub: &Hub) -> UnboundedReceiver<String> {
    let (client, lines) = unbounded_channel();
    hub.control.send(Control::Attach(client)).unwrap();
    lines
}

#[tokio::test]
async fn given_events_before_a_client_attaches_when_it_attaches_then_it_gets_them_as_a_snapshot() {
    let hub = hub();
    hub.events.event(connected("CP1", 1));
    hub.events.event(connected("CP2", 2));
    settle().await;

    let mut lines = attach(&hub);
    settle().await;

    let stations: Vec<_> = drain(&mut lines)
        .iter()
        .map(|line| serde_json::from_str::<serde_json::Value>(line).unwrap()["station"].clone())
        .collect();
    assert_eq!(stations, ["CP1", "CP2"]);
}

#[tokio::test]
async fn given_two_attached_clients_when_an_event_arrives_then_both_get_it() {
    let hub = hub();
    let mut first = attach(&hub);
    let mut second = attach(&hub);
    settle().await;

    hub.events.event(connected("CP1", 1));
    settle().await;

    assert_eq!(drain(&mut first).len(), 1);
    assert_eq!(drain(&mut second).len(), 1);
}

#[tokio::test]
async fn given_a_client_that_left_when_an_event_arrives_then_the_others_still_get_it() {
    let hub = hub();
    drop(attach(&hub));
    let mut staying = attach(&hub);
    settle().await;

    hub.events.event(connected("CP1", 1));
    settle().await;

    assert_eq!(drain(&mut staying).len(), 1);
}

#[tokio::test]
async fn given_a_forgotten_station_when_a_client_attaches_then_its_snapshot_leaves_it_out() {
    let hub = hub();
    hub.events.event(connected("CP1", 1));
    hub.events.event(connected("CP2", 2));
    settle().await;
    forget(&hub, "CP1").await;

    let mut lines = attach(&hub);
    settle().await;

    let snapshot = drain(&mut lines);
    assert_eq!(snapshot.len(), 1);
    assert!(snapshot[0].contains("CP2"));
}

#[tokio::test]
async fn given_events_queued_before_a_forget_when_it_is_handled_then_the_station_is_still_left_out()
{
    let hub = hub();
    for at in 0..50 {
        hub.events.event(connected("CP1", at));
    }

    forget(&hub, "CP1").await;
    hub.events.event(connected("CP1", 99));
    let mut lines = attach(&hub);
    settle().await;

    let snapshot = drain(&mut lines);
    assert_eq!(snapshot.len(), 1);
    assert!(snapshot[0].contains("\"at\":99"));
}

#[tokio::test]
async fn given_one_client_logs_the_wire_when_a_frame_passes_then_only_that_client_gets_it() {
    let hub = hub();
    let mut logging = log_wire(&hub, true);
    let mut other = attach(&hub);
    settle().await;

    hub.events.wire("CP1", 1, Direction::Out, HEARTBEAT);
    settle().await;

    assert_eq!(drain(&mut logging).len(), 1);
    assert!(drain(&mut other).is_empty());
}

#[tokio::test]
async fn given_wire_frames_before_a_client_attaches_when_it_attaches_then_its_snapshot_leaves_them_out()
 {
    let hub = hub();
    let _logging = log_wire(&hub, true);
    settle().await;
    hub.events.wire("CP1", 1, Direction::Out, HEARTBEAT);
    hub.events.event(connected("CP1", 2));
    settle().await;

    let mut late = attach(&hub);
    settle().await;

    let snapshot = drain(&mut late);
    assert_eq!(snapshot.len(), 1);
    assert!(snapshot[0].contains("connected"));
}

#[tokio::test]
async fn given_the_only_wire_logging_client_when_it_turns_it_off_then_frames_are_no_longer_published()
 {
    let hub = hub();
    let (client, _lines) = unbounded_channel();
    hub.control.send(Control::Attach(client.clone())).unwrap();
    hub.control
        .send(Control::WireLog(client.clone(), true))
        .unwrap();
    settle().await;
    assert!(wire_logged(&hub));

    hub.control.send(Control::WireLog(client, false)).unwrap();
    settle().await;

    assert!(!wire_logged(&hub));
}

#[tokio::test]
async fn given_the_only_wire_logging_client_when_it_leaves_then_frames_are_no_longer_published() {
    let hub = hub();
    drop(log_wire(&hub, true));
    settle().await;

    hub.events.wire("CP1", 1, Direction::Out, HEARTBEAT);
    settle().await;

    assert!(!wire_logged(&hub));
}
