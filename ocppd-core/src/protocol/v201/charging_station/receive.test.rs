use crate::api::event::LinkEvent;
use crate::api::intent::Intent;
use crate::api::io::Input;
use crate::fixtures::v201::station::{Run, boot};
use crate::protocol::v201::event::EventKind;
use serde_json::{Value, json};

fn send(run: &mut Run, action: &str, payload: Value) {
    let Value::Object(payload) = payload else {
        panic!("payload is not an object");
    };
    let action = action.to_owned();
    run.input(0, Input::Intent(Intent::Send { action, payload }));
}

fn cost() -> Value {
    json!({"vendorId": "com.example", "messageId": "RunningCost", "data": "1.20"})
}

#[test]
fn given_accepted_station_when_client_sends_data_transfer_then_sent_as_given() {
    let mut run = Run::accepted(300);

    send(&mut run, "DataTransfer", cost());

    let (_, action, payload) = run.last_call();
    assert_eq!((action.as_str(), payload), ("DataTransfer", cost()));
}

#[test]
fn given_client_data_transfer_sent_when_csms_answers_then_call_answered_with_the_payload() {
    let mut run = Run::accepted(300);
    send(&mut run, "DataTransfer", cost());

    run.answer(0, json!({"status": "Accepted"}));

    let action = "DataTransfer".into();
    let payload = json!({"status": "Accepted"});
    let answered = LinkEvent::CallAnswered { action, payload };
    assert_eq!(run.events, vec![EventKind::Link(answered)]);
}

#[test]
fn given_client_boot_notification_sent_when_csms_rejects_it_then_the_station_ignores_the_answer() {
    let mut run = Run::accepted(300);
    let request =
        json!({"reason": "PowerUp", "chargingStation": {"model": "x", "vendorName": "y"}});
    send(&mut run, "BootNotification", request);

    run.answer(0, boot("Rejected", 300));

    let has_boot_status = run
        .events
        .iter()
        .any(|event| matches!(event, EventKind::BootStatus { .. }));
    assert!(!has_boot_status, "{:?}", run.events);
}

#[test]
fn given_client_transaction_event_sent_when_csms_fails_it_then_only_call_failed_and_no_retry() {
    let mut run = Run::accepted(300);
    send(
        &mut run,
        "TransactionEvent",
        json!({"eventType": "Started"}),
    );

    run.fail(0);

    let action = "TransactionEvent".into();
    let code = "InternalError".into();
    let failed = LinkEvent::CallFailed { action, code };
    assert_eq!(run.events, vec![EventKind::Link(failed)]);
}

#[test]
fn given_accepted_station_when_client_sends_an_empty_action_then_rejected_and_nothing_sent() {
    let mut run = Run::accepted(300);

    send(&mut run, " ", cost());

    let connector = None;
    let reason = "send needs an action".into();
    let rejected = LinkEvent::IntentRejected { connector, reason };
    assert_eq!(run.events, vec![EventKind::Link(rejected)]);
    assert!(run.calls.is_empty(), "{:?}", run.calls);
}

#[test]
fn given_client_call_waiting_for_its_answer_when_disconnected_then_call_abandoned() {
    let mut run = Run::accepted(300);
    send(&mut run, "DataTransfer", cost());

    run.input(0, Input::Disconnected);

    let action = "DataTransfer".into();
    let abandoned = EventKind::Link(LinkEvent::CallAbandoned { action });
    assert!(run.events.contains(&abandoned), "{:?}", run.events);
}
