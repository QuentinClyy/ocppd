use crate::api::intent::{EvSpec, Intent};
use crate::api::io::Input;
use crate::fixtures::v16::fake_csms::{Csms, MINUTE, authorize};
use serde_json::{Value, json};

fn charging_with(settings: &[(&str, &str)]) -> Csms {
    let mut csms = Csms::booted();
    for (key, value) in settings {
        assert_eq!(csms.configure(0, key, value), "Accepted", "{key}");
    }
    let ev = EvSpec::default();
    csms.intent(0, Intent::PlugIn { connector: 1, ev });
    csms.intent(0, authorize("TAG1"));
    csms.answer(0, json!({"idTagInfo": {"status": "Accepted"}}));
    csms.answer(
        0,
        json!({"idTagInfo": {"status": "Accepted"}, "transactionId": 42}),
    );
    csms
}

fn stopped_at(mut csms: Csms, now: u64) -> Value {
    csms.intent(now, Intent::Unplug { connector: 1 });
    csms.sent("StopTransaction").pop().unwrap()
}

fn contexts(stop: &Value) -> Vec<Value> {
    stop["transactionData"]
        .as_array()
        .unwrap()
        .iter()
        .map(|meter_value| meter_value["sampledValue"][0]["context"].clone())
        .collect()
}

#[test]
fn given_no_stop_transaction_data_configured_when_the_transaction_stops_then_no_meter_values_in_it()
{
    let csms = charging_with(&[]);

    let stop = stopped_at(csms, MINUTE);

    assert!(stop.get("transactionData").is_none());
}

#[test]
fn given_stop_txn_sampled_data_when_the_transaction_stops_after_a_sample_then_begin_periodic_and_end_values()
 {
    let mut csms = charging_with(&[("StopTxnSampledData", "Energy.Active.Import.Register")]);
    csms.input(MINUTE, Input::Tick);

    let stop = stopped_at(csms, MINUTE + 5_000);

    assert_eq!(
        contexts(&stop),
        [
            json!("Transaction.Begin"),
            json!("Sample.Periodic"),
            json!("Transaction.End")
        ]
    );
}

#[test]
fn given_stop_txn_aligned_data_when_a_boundary_passes_during_the_transaction_then_its_clock_value_is_in_stop_transaction()
 {
    let settings = [
        ("ClockAlignedDataInterval", "60"),
        ("StopTxnAlignedData", "Energy.Active.Import.Register"),
    ];
    let mut csms = charging_with(&settings);
    csms.input(MINUTE, Input::Tick);

    let stop = stopped_at(csms, MINUTE + 5_000);

    assert_eq!(contexts(&stop), [json!("Sample.Clock")]);
}

#[test]
fn given_ac_station_when_soc_set_for_stop_transaction_then_rejected_as_unsupported() {
    let mut csms = Csms::booted();

    let status = csms.configure(0, "StopTxnSampledData", "SoC");

    assert_eq!(status, "Rejected");
}
