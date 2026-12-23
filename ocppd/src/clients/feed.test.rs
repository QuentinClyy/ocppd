use super::*;
use futures_util::FutureExt;
use tokio::sync::broadcast::{self, Sender};

fn feed(capacity: usize) -> (Client, Sender<Line>, Feed) {
    let (client, outbox) = Client::new();
    let (events, receiver) = broadcast::channel(capacity);
    let feed = Feed {
        snapshot: Vec::new().into_iter(),
        outbox: Some(outbox),
        events: receiver,
        wire: None,
        ended: false,
    };
    (client, events, feed)
}

fn next(feed: &mut Feed) -> Option<Option<Line>> {
    feed.next().now_or_never()
}

fn text(line: Option<Option<Line>>) -> String {
    line.flatten()
        .map(|line| line.to_string())
        .unwrap_or_default()
}

#[test]
fn given_a_queued_reply_and_a_published_event_when_read_then_the_reply_comes_first() {
    let (client, events, mut feed) = feed(4);
    client.send("reply".into());
    events.send("event\n".into()).unwrap();

    let order = [text(next(&mut feed)), text(next(&mut feed))];

    assert_eq!(order, ["reply\n", "event\n"]);
}

#[test]
fn given_a_client_that_fell_behind_on_events_when_read_then_it_is_disconnected() {
    let (_client, events, mut feed) = feed(2);
    for n in 0..3 {
        events.send(format!("event {n}\n").into()).unwrap();
    }

    let line = next(&mut feed);

    assert_eq!(line, Some(None));
}

#[test]
fn given_a_client_whose_requests_ended_when_an_event_is_published_then_it_still_gets_it() {
    let (client, events, mut feed) = feed(4);
    drop(client);
    events.send("event\n".into()).unwrap();

    let line = text(next(&mut feed));

    assert_eq!(line, "event\n");
}

#[test]
fn given_a_client_logging_the_wire_when_a_frame_is_published_then_it_gets_it() {
    let (client, _events, mut feed) = feed(4);
    let (wire, receiver) = broadcast::channel(4);
    client.log_wire(Some(receiver));
    next(&mut feed);

    wire.send("frame\n".into()).unwrap();

    assert_eq!(text(next(&mut feed)), "frame\n");
}

#[test]
fn given_a_client_that_stopped_logging_the_wire_when_a_frame_is_published_then_it_gets_nothing() {
    let (client, _events, mut feed) = feed(4);
    let (wire, receiver) = broadcast::channel::<Line>(4);
    client.log_wire(Some(receiver));
    client.log_wire(None);
    next(&mut feed);

    let _ = wire.send("frame\n".into());

    assert_eq!(next(&mut feed), None);
}

#[test]
fn given_a_client_that_fell_behind_on_the_wire_when_read_then_it_is_told_how_many_frames_it_skipped_and_gets_the_newest()
 {
    let (client, _events, mut feed) = feed(4);
    let (wire, receiver) = broadcast::channel(2);
    client.log_wire(Some(receiver));
    next(&mut feed);
    for n in 0..5 {
        wire.send(format!("frame {n}\n").into()).unwrap();
    }

    let skipped: serde_json::Value = serde_json::from_str(&text(next(&mut feed))).unwrap();
    let newest = [text(next(&mut feed)), text(next(&mut feed))];

    assert_eq!(
        (&skipped["kind"], &skipped["count"]),
        (&"wire_skipped".into(), &3.into())
    );
    assert_eq!(newest, ["frame 3\n", "frame 4\n"]);
}

#[test]
fn given_a_snapshot_of_more_than_one_batch_when_read_then_it_comes_in_batches_before_events() {
    let (_client, events, mut feed) = feed(4);
    feed.snapshot = vec![String::from("state"); SNAPSHOT_BATCH + 1].into_iter();
    events.send("event\n".into()).unwrap();

    let reads = [
        text(next(&mut feed)),
        text(next(&mut feed)),
        text(next(&mut feed)),
    ];

    assert_eq!(reads[0], "state\n".repeat(SNAPSHOT_BATCH));
    assert_eq!(reads[1], "state\n");
    assert_eq!(reads[2], "event\n");
}

#[test]
fn given_lines_already_waiting_when_a_batch_is_read_then_they_come_in_one_batch() {
    let (_client, events, mut feed) = feed(4);
    events.send("first\n".into()).unwrap();
    events.send("second\n".into()).unwrap();

    let batch = feed.next_batch().now_or_never().flatten();

    assert_eq!(batch.as_deref(), Some("first\nsecond\n"));
}

#[test]
fn given_one_line_waiting_when_a_batch_is_read_then_it_comes_at_once_without_waiting_for_more() {
    let (_client, events, mut feed) = feed(4);
    events.send("only\n".into()).unwrap();

    let batch = feed.next_batch().now_or_never().flatten();

    assert_eq!(batch.as_deref(), Some("only\n"));
}

#[test]
fn given_lines_waiting_when_the_feed_closes_then_the_batch_keeps_them_and_the_next_one_ends() {
    let (client, events, mut feed) = feed(4);
    events.send("first\n".into()).unwrap();
    events.send("second\n".into()).unwrap();
    drop((client, events));

    let batches = [
        feed.next_batch().now_or_never().flatten(),
        feed.next_batch().now_or_never().flatten(),
    ];

    assert_eq!(batches, [Some("first\nsecond\n".into()), None]);
}
