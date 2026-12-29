use crate::api::event::LinkEvent;
use crate::api::intent::Intent;
use crate::api::io::{Input, Output};
use crate::fixtures::v16::raw::{
    accepted_charge_point, boot_response, calls, kinds, only_call, result,
};
use crate::protocol::v16::charge_point::ChargePoint;
use crate::protocol::v16::event::EventKind;
use serde_json::{Value, json};

fn send(charge_point: &mut ChargePoint, action: &str, payload: Value) -> Vec<Output> {
    let Value::Object(payload) = payload else {
        panic!("payload is not an object");
    };
    let action = action.to_owned();
    charge_point.handle(2_000, Input::Intent(Intent::Send { action, payload }))
}

fn cost() -> Value {
    json!({"vendorId": "com.example", "messageId": "RunningCost", "data": "1.20"})
}

#[test]
fn given_accepted_charge_point_when_client_sends_data_transfer_then_sent_as_given() {
    let mut charge_point = accepted_charge_point(1_000, 300);

    let outputs = send(&mut charge_point, "DataTransfer", cost());

    let (_, action, payload) = only_call(&outputs);
    assert_eq!((action.as_str(), payload), ("DataTransfer", cost()));
}

#[test]
fn given_client_data_transfer_sent_when_csms_answers_then_call_answered_with_the_payload() {
    let mut charge_point = accepted_charge_point(1_000, 300);
    let (id, _, _) = only_call(&send(&mut charge_point, "DataTransfer", cost()));

    let outputs = charge_point.handle(3_000, result(&id, json!({"status": "Accepted"})));

    let action = "DataTransfer".into();
    let payload = json!({"status": "Accepted"});
    let answered = LinkEvent::CallAnswered { action, payload };
    assert_eq!(kinds(&outputs), vec![EventKind::Link(answered)]);
}

#[test]
fn given_client_boot_notification_sent_when_csms_rejects_it_then_the_station_ignores_the_answer() {
    let mut charge_point = accepted_charge_point(1_000, 300);
    let request = json!({"chargePointModel": "x", "chargePointVendor": "y"});
    let (id, _, _) = only_call(&send(&mut charge_point, "BootNotification", request));

    let outputs = charge_point.handle(3_000, result(&id, boot_response("Rejected", 300)));

    let has_boot_status = kinds(&outputs)
        .iter()
        .any(|kind| matches!(kind, EventKind::BootStatus { .. }));
    assert!(!has_boot_status, "{outputs:?}");
}

#[test]
fn given_client_start_transaction_sent_when_csms_fails_it_then_only_call_failed_and_no_retry() {
    let mut charge_point = accepted_charge_point(1_000, 300);
    let request = json!({"connectorId": 1, "idTag": "TAG1", "meterStart": 0, "timestamp": "2026-10-19T00:00:00Z"});
    let (id, _, _) = only_call(&send(&mut charge_point, "StartTransaction", request));
    let error = json!([4, id, "InternalError", "", {}]).to_string();

    let outputs = charge_point.handle(3_000, Input::Frame(error));

    let action = "StartTransaction".into();
    let code = "InternalError".into();
    let failed = LinkEvent::CallFailed { action, code };
    assert_eq!(kinds(&outputs), vec![EventKind::Link(failed)]);
}

#[test]
fn given_accepted_charge_point_when_client_sends_an_empty_action_then_rejected_and_nothing_sent() {
    let mut charge_point = accepted_charge_point(1_000, 300);

    let outputs = send(&mut charge_point, " ", cost());

    let connector = None;
    let reason = "send needs an action".into();
    let rejected = LinkEvent::IntentRejected { connector, reason };
    assert_eq!(kinds(&outputs), vec![EventKind::Link(rejected)]);
    assert!(calls(&outputs).is_empty(), "{outputs:?}");
}

fn abandoned(action: &str) -> EventKind {
    let action = action.into();
    EventKind::Link(LinkEvent::CallAbandoned { action })
}

#[test]
fn given_client_call_waiting_for_its_answer_when_disconnected_then_call_abandoned() {
    let mut charge_point = accepted_charge_point(1_000, 300);
    send(&mut charge_point, "DataTransfer", cost());

    let outputs = charge_point.handle(3_000, Input::Disconnected);

    assert!(
        kinds(&outputs).contains(&abandoned("DataTransfer")),
        "{outputs:?}"
    );
}

#[test]
fn given_client_call_waiting_for_its_answer_when_power_cut_without_backup_then_call_abandoned() {
    let mut charge_point = accepted_charge_point(1_000, 300);
    let backup = false;
    charge_point.handle(1_500, Input::Intent(Intent::BackupPower { backup }));
    send(&mut charge_point, "DataTransfer", cost());

    let outputs = charge_point.handle(3_000, Input::Intent(Intent::PowerCut));

    assert!(
        kinds(&outputs).contains(&abandoned("DataTransfer")),
        "{outputs:?}"
    );
}

#[test]
fn given_accepted_charge_point_when_client_sends_stop_transaction_without_id_then_sent_as_given() {
    let mut charge_point = accepted_charge_point(1_000, 300);
    let request = json!({"meterStop": 5});

    let outputs = send(&mut charge_point, "StopTransaction", request.clone());

    let (_, action, payload) = only_call(&outputs);
    assert_eq!((action.as_str(), payload), ("StopTransaction", request));
}
