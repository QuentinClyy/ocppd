use crate::api::event::LinkEvent;
use crate::api::intent::Intent;
use crate::api::io::{Input, Output};
use crate::fixtures::v16::raw::{
    accepted_charge_point, boot_response, charge_point, kinds, only_call, result, station,
};
use crate::protocol::v16::charge_point::ChargePoint;
use crate::protocol::v16::event::EventKind;
use crate::station::Station;
use crate::wire::frame::Frame;
use serde_json::json;

#[test]
fn given_pending_boot_when_answer_with_an_unknown_id_arrives_then_reported_as_unknown_response() {
    let mut charge_point = charge_point();
    charge_point.handle(0, Input::Connected);

    let outputs = charge_point.handle(1_000, result("nope", json!({})));

    assert_eq!(
        kinds(&outputs),
        vec![EventKind::Link(LinkEvent::UnknownResponse {
            id: "nope".into()
        })]
    );
}

#[test]
fn given_unknown_response_ignored_when_the_real_answer_arrives_then_the_pending_boot_still_resolves()
 {
    let mut charge_point = charge_point();
    let (id, _, _) = only_call(&charge_point.handle(0, Input::Connected));
    charge_point.handle(1_000, result("nope", json!({})));

    let outputs = charge_point.handle(1_000, result(&id, boot_response("Accepted", 300)));

    assert_eq!(only_call(&outputs).1, "SecurityEventNotification");
}

#[test]
fn given_accepted_charge_point_when_2_0_1_call_received_then_not_implemented_error() {
    let mut charge_point = accepted_charge_point(1_000, 300);
    let call = json!([2, "abc", "GetVariables", {}]).to_string();

    let outputs = charge_point.handle(2_000, Input::Frame(call));

    assert_eq!(
        outputs,
        vec![Output::Send(Frame::CallError {
            id: "abc".into(),
            code: "NotImplemented".into(),
            description: "GetVariables is not implemented".into(),
            details: json!({}),
        })]
    );
}

#[test]
fn given_pending_boot_when_csms_call_received_then_answered_right_away() {
    let mut charge_point = charge_point();
    charge_point.handle(0, Input::Connected);
    let call = json!([2, "abc", "GetVariables", {}]).to_string();

    let outputs = charge_point.handle(1_000, Input::Frame(call));

    assert!(matches!(
        outputs[..],
        [Output::Send(Frame::CallError { .. })]
    ));
}

#[test]
fn given_new_charge_point_when_frame_is_not_json_then_reported_as_rejected() {
    let mut charge_point = charge_point();

    let outputs = charge_point.handle(0, Input::Frame("nope".into()));

    assert_eq!(
        kinds(&outputs),
        vec![EventKind::Link(LinkEvent::FrameRejected {
            reason: "frame is not valid JSON".into()
        })]
    );
}

#[test]
fn given_accepted_charge_point_when_disconnected_then_reported_and_no_deadline() {
    let mut charge_point = accepted_charge_point(1_000, 300);

    let outputs = charge_point.handle(2_000, Input::Disconnected);

    assert_eq!(
        kinds(&outputs),
        vec![EventKind::Link(LinkEvent::Disconnected)]
    );
    assert_eq!(charge_point.next_deadline(), None);
}

fn data_transfer(station: Station, vendor_id: &str) -> Vec<Output> {
    let mut charge_point = ChargePoint::new(station).unwrap();
    let request = json!({"vendorId": vendor_id, "messageId": "RunningCost", "data": "1.20"});
    let call = json!([2, "abc", "DataTransfer", request]).to_string();
    charge_point.handle(0, Input::Frame(call))
}

fn answered(status: &str) -> Vec<Output> {
    vec![Output::Send(Frame::CallResult {
        id: "abc".into(),
        payload: json!({"status": status}),
    })]
}

#[test]
fn given_no_vendor_extensions_when_data_transfer_received_then_unknown_vendor_id() {
    let outputs = data_transfer(station(), "com.example");

    assert_eq!(outputs, answered("UnknownVendorId"));
}

#[test]
fn given_charge_point_accepting_a_vendor_when_data_transfer_from_it_received_in_other_case_then_accepted()
 {
    let station = Station {
        data_transfer_vendors: vec!["com.example".into()],
        ..station()
    };

    let outputs = data_transfer(station, "COM.Example");

    assert_eq!(outputs, answered("Accepted"));
}

#[test]
fn given_accepted_charge_point_when_vendors_set_then_reported_and_data_transfer_from_them_accepted()
{
    let mut charge_point = accepted_charge_point(1_000, 300);
    let vendors = vec!["com.example".to_owned()];

    let outputs = charge_point.handle(
        2_000,
        Input::Intent(Intent::SetDataTransferVendors { vendors }),
    );

    let vendors = vec!["com.example".to_owned()];
    let changed = LinkEvent::DataTransferVendorsChanged { vendors };
    assert_eq!(kinds(&outputs), vec![EventKind::Link(changed)]);
    let request = json!({"vendorId": "com.example", "messageId": "RunningCost"});
    let call = json!([2, "abc", "DataTransfer", request]).to_string();
    let answer = charge_point.handle(3_000, Input::Frame(call));
    assert_eq!(answer, answered("Accepted"));
}
