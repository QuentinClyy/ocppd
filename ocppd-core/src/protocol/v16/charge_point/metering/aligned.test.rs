use crate::api::intent::EvSpec;
use crate::api::io::Input;
use crate::fixtures::v16::fake_csms::{Csms, MINUTE};
use serde_json::{Value, json};

const QUARTER: u64 = 15 * MINUTE;

fn aligned(mut csms: Csms, interval: &str, measurands: &str) -> Csms {
    csms.configure(0, "MeterValueSampleInterval", "0");
    let statuses = [
        csms.configure(0, "ClockAlignedDataInterval", interval),
        csms.configure(0, "MeterValuesAlignedData", measurands),
    ];
    assert_eq!(statuses, ["Accepted", "Accepted"]);
    csms
}

fn first_value(meter_values: &Value) -> &Value {
    &meter_values["meterValue"][0]["sampledValue"][0]
}

#[test]
fn given_idle_station_aligned_on_the_quarter_when_the_quarter_passes_then_clock_meter_values_without_a_transaction()
 {
    let mut csms = aligned(Csms::booted(), "900", "Energy.Active.Import.Register");

    csms.input(QUARTER, Input::Tick);

    let sent = csms.sent("MeterValues");
    assert_eq!(sent.len(), 1);
    assert_eq!(sent[0]["connectorId"], 1);
    assert!(sent[0].get("transactionId").is_none());
    assert_eq!(first_value(&sent[0])["context"], "Sample.Clock");
}

#[test]
fn given_charging_ev_aligned_on_the_quarter_when_the_quarter_passes_then_clock_meter_values_carry_the_transaction()
 {
    let charging = Csms::charging(0, EvSpec::default());
    let mut csms = aligned(charging, "900", "Energy.Active.Import.Register");

    csms.input(QUARTER, Input::Tick);

    let sent = csms.sent("MeterValues");
    assert_eq!(sent[0]["transactionId"], 42);
    assert_eq!(first_value(&sent[0])["context"], "Sample.Clock");
}

#[test]
fn given_charging_ev_aligned_every_minute_when_two_minutes_pass_then_each_interval_counts_only_its_own_minute()
 {
    let charging = Csms::charging(0, EvSpec::default());
    let both = "Energy.Active.Import.Register,Energy.Active.Import.Interval";
    let mut csms = aligned(charging, "60", both);

    csms.input(MINUTE, Input::Tick);
    csms.input(2 * MINUTE, Input::Tick);

    let readings: Vec<(f64, f64)> = csms
        .sent("MeterValues")
        .iter()
        .map(|sent| {
            let values = &sent["meterValue"][0]["sampledValue"];
            let read = |at: usize| values[at]["value"].as_str().unwrap().parse().unwrap();
            (read(0), read(1))
        })
        .collect();
    let [
        (first_register, first_interval),
        (second_register, second_interval),
    ] = readings[..]
    else {
        panic!("{readings:?}");
    };
    assert!(first_interval > 0.0);
    assert!((first_interval - first_register).abs() <= 1.0);
    assert!((second_interval - (second_register - first_register)).abs() <= 1.0);
}

#[test]
fn given_station_with_a_main_meter_when_the_quarter_passes_then_connector_0_reports_the_grid_without_what_only_a_connector_offers()
 {
    let mut station = Csms::booted();
    station.charge_point.station.main_meter = true;
    let measurands = "Energy.Active.Import.Register,Current.Offered,Voltage";
    let mut csms = aligned(station, "900", measurands);

    csms.input(QUARTER, Input::Tick);

    let main = csms
        .sent("MeterValues")
        .into_iter()
        .find(|sent| sent["connectorId"] == 0)
        .unwrap();
    let reported: Vec<(Value, Value)> = main["meterValue"][0]["sampledValue"]
        .as_array()
        .unwrap()
        .iter()
        .map(|value| (value["measurand"].clone(), value["location"].clone()))
        .collect();
    assert_eq!(
        reported[0],
        (json!("Energy.Active.Import.Register"), json!("Inlet"))
    );
    assert!(
        reported[1..]
            .iter()
            .all(|(measurand, location)| *measurand == "Voltage" && *location == "Inlet")
    );
}

#[test]
fn given_aligned_station_offline_when_the_boundary_passes_then_it_does_not_wake_for_it_again() {
    let mut csms = aligned(Csms::booted(), "60", "Energy.Active.Import.Register");
    csms.input(1_000, Input::Disconnected);

    csms.input(MINUTE, Input::Tick);

    let deadline = csms.charge_point.next_deadline();
    assert!(deadline.is_none_or(|at| at > MINUTE), "{deadline:?}");
}

#[test]
fn given_ev_charged_for_10_minutes_unaligned_when_aligned_every_minute_then_the_first_interval_counts_only_its_minute()
 {
    let mut csms = Csms::charging(0, EvSpec::default());
    csms.configure(0, "MeterValueSampleInterval", "0");
    csms.input(10 * MINUTE, Input::Tick);
    let both = "Energy.Active.Import.Register,Energy.Active.Import.Interval";
    csms.configure(10 * MINUTE, "ClockAlignedDataInterval", "60");
    csms.configure(10 * MINUTE, "MeterValuesAlignedData", both);

    csms.input(11 * MINUTE, Input::Tick);

    let sent = csms.sent("MeterValues").pop().unwrap();
    let values = &sent["meterValue"][0]["sampledValue"];
    let read = |at: usize| -> f64 { values[at]["value"].as_str().unwrap().parse().unwrap() };
    let (register, interval) = (read(0), read(1));
    assert!(
        interval > 0.0 && interval < register / 5.0,
        "{interval} of {register}"
    );
}
