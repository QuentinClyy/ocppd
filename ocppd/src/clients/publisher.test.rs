use super::*;

#[test]
fn given_no_client_logs_the_wire_when_a_frame_passes_then_nothing_is_published() {
    let (publisher, mut inbox) = Publisher::new();

    publisher.wire("CP1", 1, Direction::Out, "[2,\"1\",\"Heartbeat\",{}]");

    assert!(inbox.try_recv().is_err());
}

#[test]
fn given_a_client_logs_the_wire_when_a_frame_passes_then_it_is_published_verbatim() {
    let (publisher, mut inbox) = Publisher::new();
    publisher.wire_logged().store(true, Ordering::Relaxed);

    publisher.wire("CP1", 1, Direction::In, "[3,\"1\",{}]");

    let Ok(Published::Wire(wire)) = inbox.try_recv() else {
        panic!("no wire line");
    };
    assert_eq!(
        serde_json::to_string(&wire).unwrap(),
        r#"{"kind":"wire","station":"CP1","at":1,"direction":"in","frame":"[3,\"1\",{}]"}"#
    );
}
