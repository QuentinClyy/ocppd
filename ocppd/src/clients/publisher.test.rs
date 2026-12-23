use super::*;
use ocppd_core::api::event::{Kind, LinkEvent};
use ocppd_core::protocol::v16::event::EventKind;

fn connected(at: u64) -> Event {
    Event {
        station: "CP1".into(),
        at,
        kind: Kind::V16(EventKind::Link(LinkEvent::Connected)),
    }
}

#[test]
fn given_no_client_logs_the_wire_when_a_frame_passes_then_nothing_is_published() {
    let (publisher, _events) = Publisher::new();
    let late = publisher.subscribe_wire();
    drop(late);

    publisher.wire("CP1", 1, Direction::Out, "[2,\"1\",\"Heartbeat\",{}]");

    assert_eq!(publisher.subscribe_wire().len(), 0);
}

#[test]
fn given_a_client_logs_the_wire_when_a_frame_passes_then_it_gets_the_frame_verbatim_as_one_line() {
    let (publisher, _events) = Publisher::new();
    let mut wire = publisher.subscribe_wire();

    publisher.wire("CP1", 1, Direction::In, "[3,\"1\",{}]");

    assert_eq!(
        &*wire.try_recv().unwrap(),
        "{\"kind\":\"wire\",\"station\":\"CP1\",\"at\":1,\"direction\":\"in\",\"frame\":\"[3,\\\"1\\\",{}]\"}\n"
    );
}

#[test]
fn given_a_full_queue_when_events_keep_coming_then_they_are_skipped() {
    let (publisher, mut events) = Publisher::queued(2);

    (1..=4).for_each(|at| publisher.event(connected(at)));

    let queued: Vec<_> = std::iter::from_fn(|| events.try_recv().ok()).collect();
    assert_eq!(
        queued,
        [
            Published::Event(connected(1)),
            Published::Event(connected(2))
        ]
    );
}

#[test]
fn given_skipped_events_when_the_queue_has_room_again_then_their_count_comes_before_the_next_event()
{
    let (publisher, mut events) = Publisher::queued(2);
    (1..=4).for_each(|at| publisher.event(connected(at)));
    while events.try_recv().is_ok() {}

    publisher.event(connected(5));

    let queued: Vec<_> = std::iter::from_fn(|| events.try_recv().ok()).collect();
    assert_eq!(
        queued,
        [Published::Skipped(2), Published::Event(connected(5))]
    );
}
