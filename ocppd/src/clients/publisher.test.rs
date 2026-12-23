use super::*;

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
