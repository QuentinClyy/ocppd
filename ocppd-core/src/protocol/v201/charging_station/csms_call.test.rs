use crate::api::event::LinkEvent;
use crate::api::intent::Intent;
use crate::api::io::Input;
use crate::fixtures::v201::station::{Run, station};
use crate::protocol::v201::event::EventKind;
use crate::station::Station;
use serde_json::{Value, json};

fn custom(mut payload: Value) -> Value {
    payload["customData"] = json!({"vendorId": "org.openchargealliance.Test", "note": 1});
    payload
}

fn offline_threshold() -> Value {
    custom(
        json!({"component": {"name": "OCPPCommCtrlr"}, "variable": {"name": "OfflineThreshold"}, "attributeType": "Actual"}),
    )
}

fn set_200(run: &mut Run) -> Value {
    let mut data = offline_threshold();
    data["attributeValue"] = json!("200");
    let request = custom(json!({"setVariableData": [data]}));
    let result = run.result(0, "SetVariables", request)["setVariableResult"][0].clone();
    run.answer_all(0);
    result
}

#[test]
fn given_no_vendor_extensions_when_data_transfer_received_then_unknown_vendor_id_per_p01_and_tc_p_01()
 {
    let mut run = Run::accepted(300);
    let request = json!({"vendorId": "com.example", "messageId": "Ping", "data": {"n": 1}});

    let response = run.result(0, "DataTransfer", request);

    assert_eq!(response, json!({"status": "UnknownVendorId"}));
}

#[test]
fn given_booted_station_when_set_variables_carries_custom_data_then_accepted_per_tc_p_03() {
    let mut run = Run::accepted(300);

    let result = set_200(&mut run);

    assert_eq!(result["attributeStatus"], "Accepted");
}

#[test]
fn given_value_set_with_custom_data_when_read_with_custom_data_then_reported_per_tc_p_03() {
    let mut run = Run::accepted(300);
    set_200(&mut run);
    let request = custom(json!({"getVariableData": [offline_threshold()]}));

    let result = run.result(0, "GetVariables", request)["getVariableResult"][0].clone();

    assert_eq!(result["attributeStatus"], "Accepted");
    assert_eq!(result["attributeValue"], "200");
}

#[test]
fn given_station_accepting_a_vendor_when_data_transfer_from_it_received_in_other_case_then_accepted()
 {
    let station = Station {
        data_transfer_vendors: vec!["com.example".into()],
        ..station(1)
    };
    let mut run = Run::of(station);
    let request = json!({"vendorId": "COM.Example", "messageId": "RunningCost", "data": "1.20"});

    let response = run.result(0, "DataTransfer", request);

    assert_eq!(response, json!({"status": "Accepted"}));
}

#[test]
fn given_booted_station_when_vendors_set_then_reported_and_data_transfer_from_them_accepted() {
    let mut run = Run::accepted(300);
    let vendors = vec!["com.example".to_owned()];

    run.input(0, Input::Intent(Intent::SetDataTransferVendors { vendors }));

    let vendors = vec!["com.example".to_owned()];
    let changed = LinkEvent::DataTransferVendorsChanged { vendors };
    assert_eq!(run.events, vec![EventKind::Link(changed)]);
    let request = json!({"vendorId": "com.example", "messageId": "RunningCost"});
    let response = run.result(0, "DataTransfer", request);
    assert_eq!(response, json!({"status": "Accepted"}));
}
