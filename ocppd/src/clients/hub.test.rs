use super::*;
use crate::clients::feed::{self, Feed};
use crate::clients::publisher::Publisher;
use futures_util::FutureExt;
use ocppd_core::api::event::{Event, Kind, LinkEvent};
use ocppd_core::protocol::v16::event::EventKind;
use tokio::sync::mpsc::{UnboundedSender, channel, unbounded_channel};
use tokio::sync::oneshot;

fn connected(station: &str, at: u64) -> Event {
    Event {
        station: station.into(),
        at,
        kind: Kind::V16(EventKind::Link(LinkEvent::Connected)),
    }
}

fn drain(feed: &mut Feed) -> Vec<String> {
    let mut drained = Vec::new();
    while let Some(Some(line)) = feed.next().now_or_never() {
        drained.extend(line.lines().map(str::to_owned));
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
    tokio::spawn(run(published, control_inbox));
    Hub { events, control }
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

async fn attach(hub: &Hub) -> Feed {
    feed::attach(&hub.control).await.unwrap().1
}

#[tokio::test]
async fn given_events_before_a_client_attaches_when_it_attaches_then_it_gets_them_as_a_snapshot() {
    let hub = hub();
    hub.events.event(connected("CP1", 1));
    hub.events.event(connected("CP2", 2));
    settle().await;

    let mut lines = attach(&hub).await;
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
    let mut first = attach(&hub).await;
    let mut second = attach(&hub).await;
    settle().await;

    hub.events.event(connected("CP1", 1));
    settle().await;

    assert_eq!(drain(&mut first).len(), 1);
    assert_eq!(drain(&mut second).len(), 1);
}

#[tokio::test]
async fn given_a_client_that_left_when_an_event_arrives_then_the_others_still_get_it() {
    let hub = hub();
    drop(attach(&hub).await);
    let mut staying = attach(&hub).await;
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

    let mut lines = attach(&hub).await;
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
    let mut lines = attach(&hub).await;
    settle().await;

    let snapshot = drain(&mut lines);
    assert_eq!(snapshot.len(), 1);
    assert!(snapshot[0].contains("\"at\":99"));
}

#[tokio::test]
async fn given_a_snapshot_larger_than_a_client_backlog_when_a_client_attaches_then_it_gets_all_of_it()
 {
    let hub = hub();
    let stations = feed::OUTBOX_BACKLOG + 1;
    for n in 0..stations {
        hub.events.event(connected(&format!("CP{n}"), n as u64));
    }
    forget(&hub, "none").await;

    let mut lines = attach(&hub).await;

    assert_eq!(drain(&mut lines).len(), stations);
}

#[tokio::test]
async fn given_skipped_events_when_the_hub_publishes_then_clients_get_one_events_skipped_line_with_the_count()
 {
    let (published, inbox) = channel(4);
    let (control, control_inbox) = unbounded_channel();
    tokio::spawn(run(inbox, control_inbox));
    let mut feed = feed::attach(&control).await.unwrap().1;

    published.send(Published::Skipped(3)).await.unwrap();
    settle().await;

    let line: serde_json::Value = serde_json::from_str(&drain(&mut feed)[0]).unwrap();
    assert_eq!(
        (line["kind"].clone(), line["count"].clone()),
        (json!("events_skipped"), json!(3))
    );
}
