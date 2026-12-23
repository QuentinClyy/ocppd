use super::*;
use std::sync::mpsc::channel;
use std::time::Duration;

#[test]
fn given_the_clients_thread_when_a_task_is_spawned_on_it_then_it_runs_there() {
    let clients = start().expect("clients thread");
    let (sender, receiver) = channel();

    clients.spawn(async move { sender.send(std::thread::current().name().map(str::to_owned)) });

    let name = receiver.recv_timeout(Duration::from_secs(5)).expect("ran");
    assert_eq!(name.as_deref(), Some("clients"));
}
