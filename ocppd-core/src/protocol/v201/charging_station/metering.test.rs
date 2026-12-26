use super::measurands;
use crate::api::io::Input;
use crate::fixtures::v201::metering::{charging, configure, sent, tick, unplug};
use crate::fixtures::v201::station::{MINUTE, Run, station};
use crate::protocol::v201::messages::datatypes::meter_value::ReadingContext;
use crate::station::charge::Current;
use serde_json::{Value, json};

fn clock_aligned_two_evses() -> Run {
    let mut run = Run::accepted_with(2, 86_400);
    configure(
        &mut run,
        &[
            ("AlignedDataCtrlr.Interval", "900"),
            ("SampledDataCtrlr.TxUpdatedInterval", "0"),
        ],
    );
    run
}

fn aligned_ended() -> Run {
    let mut run = Run::accepted(86_400);
    configure(
        &mut run,
        &[
            ("AlignedDataCtrlr.TxEndedInterval", "60"),
            ("SampledDataCtrlr.TxEndedMeasurands", ""),
            ("SampledDataCtrlr.TxUpdatedInterval", "0"),
        ],
    );
    run
}

#[test]
fn given_aligned_interval_of_15_min_when_time_passes_then_next_boundary_scheduled_per_j01_fr_14() {
    let mut run = clock_aligned_two_evses();

    run.input(100_000, Input::Tick);

    assert_eq!(run.station.next_deadline(), Some(900_000));
}

#[test]
fn given_one_charging_and_one_idle_evse_when_the_clock_boundary_passes_then_meter_values_for_the_idle_one_and_a_clock_event_for_the_other_per_j01_fr_02_fr_14_fr_22_and_tc_j_01_j_02()
 {
    let mut run = clock_aligned_two_evses();
    run.input(100_000, Input::Tick);
    charging(&mut run, 200_000);

    tick(&mut run, 900_000);

    let meter_values = sent(&run, "MeterValues");
    assert_eq!(meter_values.len(), 1, "only the idle EVSE");
    assert_eq!(meter_values[0]["evseId"], 2, "J01.FR.02");
    assert_eq!(
        meter_values[0]["meterValue"][0]["sampledValue"][0]["context"],
        "Sample.Clock"
    );
    let clock = sent(&run, "TransactionEvent").pop().unwrap();
    assert_eq!(clock["triggerReason"], "MeterValueClock");
    assert_eq!(clock["evse"]["id"], 1);
    assert_eq!(run.station.next_deadline(), Some(1_800_000));
}

#[test]
fn given_booted_station_when_unsupported_measurand_configured_then_refused() {
    let mut run = Run::accepted(86_400);

    let accepted = run
        .station
        .configure("SampledDataCtrlr.TxUpdatedMeasurands", "RPM");

    assert!(!accepted);
}

#[test]
fn given_booted_station_when_supported_measurands_configured_then_accepted() {
    let mut run = Run::accepted(86_400);

    let accepted = run.station.configure(
        "SampledDataCtrlr.TxUpdatedMeasurands",
        "Voltage,Current.Import",
    );

    assert!(accepted);
}

#[test]
fn given_aligned_ended_interval_of_1_min_when_ev_starts_charging_then_first_boundary_scheduled_per_j01()
 {
    let mut run = aligned_ended();

    charging(&mut run, 10_000);

    assert_eq!(run.station.next_deadline(), Some(MINUTE));
}

#[test]
fn given_aligned_ended_interval_and_two_boundaries_passed_when_unplugged_then_ended_carries_the_clock_values_per_j01_and_tc_j_03()
 {
    let mut run = aligned_ended();
    charging(&mut run, 10_000);
    for now in [MINUTE, 2 * MINUTE] {
        tick(&mut run, now);
    }

    unplug(&mut run, 2 * MINUTE + 5_000);

    let ended = sent(&run, "TransactionEvent").pop().unwrap();
    let samples: Vec<_> = ended["meterValue"]
        .as_array()
        .unwrap()
        .iter()
        .map(|meter_value| {
            (
                meter_value["timestamp"].clone(),
                meter_value["sampledValue"][0]["context"].clone(),
            )
        })
        .collect();
    assert_eq!(
        samples,
        vec![
            (json!("1970-01-01T00:01:00Z"), json!("Sample.Clock")),
            (json!("1970-01-01T00:02:00Z"), json!("Sample.Clock")),
        ]
    );
}

#[test]
fn given_dc_station_charging_when_a_meter_value_is_sampled_then_dc_voltage_at_the_outlet_and_grid_phases_at_the_inlet()
 {
    let mut run = Run::accepted(86_400);
    run.station.station.connectors[0].current = Current::Dc;
    configure(
        &mut run,
        &[("SampledDataCtrlr.TxUpdatedMeasurands", "Voltage")],
    );
    charging(&mut run, 100_000);

    let sampled = run.station.meter_value(
        200_000,
        0,
        ("SampledDataCtrlr", "TxUpdatedMeasurands"),
        ReadingContext::SamplePeriodic,
    );

    let values = json!(sampled.unwrap())["sampledValue"].clone();
    let at = |location: &str| -> Vec<Value> {
        let all = values.as_array().unwrap().iter();
        all.filter(|value| value["location"] == location)
            .cloned()
            .collect()
    };
    let outlet = at("Outlet");
    assert_eq!(outlet.len(), 1);
    assert!(outlet[0].get("phase").is_none());
    assert!(outlet[0]["value"].as_f64().unwrap() > 300.0);
    let inlet: Vec<Value> = at("Inlet")
        .iter()
        .map(|value| value["phase"].clone())
        .collect();
    assert_eq!(inlet, vec![json!("L1-N"), json!("L2-N"), json!("L3-N")]);
}

#[test]
fn given_ac_station_when_soc_measurand_configured_then_refused_as_the_ev_never_sends_it() {
    let mut run = Run::accepted(86_400);

    let accepted = run
        .station
        .configure("SampledDataCtrlr.TxUpdatedMeasurands", "SoC");

    assert!(!accepted);
}

#[test]
fn given_dc_station_when_soc_measurand_configured_then_accepted() {
    let mut dc = station(1);
    dc.connectors[0].current = Current::Dc;
    let mut run = Run::of(dc);

    let accepted = run
        .station
        .configure("SampledDataCtrlr.TxUpdatedMeasurands", "SoC");

    assert!(accepted);
}

#[test]
fn given_dc_station_when_precharging_then_suspended_ev_until_the_current_starts() {
    let mut run = Run::accepted(86_400);
    run.station.station.connectors[0].current = Current::Dc;
    charging(&mut run, 0);
    let precharging = sent(&run, "TransactionEvent").pop().unwrap();

    let deadline = run.station.next_deadline();
    tick(&mut run, 5_001);
    let started = sent(&run, "TransactionEvent").pop().unwrap();

    assert_eq!(
        precharging["transactionInfo"]["chargingState"],
        "SuspendedEV"
    );
    assert_eq!(deadline, Some(5_001));
    assert_eq!(started["transactionInfo"]["chargingState"], "Charging");
    assert_eq!(started["triggerReason"], "ChargingStateChanged");
    assert_ne!(run.station.next_deadline(), Some(5_001));
}

fn sampled_with(current: Current, measurands: &str) -> Value {
    let mut run = Run::accepted(86_400);
    run.station.station.connectors[0].current = current;
    configure(
        &mut run,
        &[("SampledDataCtrlr.TxUpdatedMeasurands", measurands)],
    );
    charging(&mut run, 0);
    let sampled = run.station.meter_value(
        MINUTE,
        0,
        ("SampledDataCtrlr", "TxUpdatedMeasurands"),
        ReadingContext::SamplePeriodic,
    );
    json!(sampled.unwrap())["sampledValue"].clone()
}

fn reported(sampled: &Value, measurand: &str) -> Vec<Value> {
    let all = sampled.as_array().unwrap().iter();
    all.filter(|value| value["measurand"] == measurand)
        .cloned()
        .collect()
}

#[test]
fn given_every_ac_measurand_configured_when_sampled_then_each_is_reported() {
    let supported = measurands(Current::Ac);

    let sampled = sampled_with(Current::Ac, &supported);

    let missing: Vec<_> = supported
        .split(',')
        .filter(|measurand| reported(&sampled, measurand).is_empty())
        .collect();
    assert!(missing.is_empty(), "{missing:?}");
}

#[test]
fn given_charging_dc_ev_when_grid_measurands_sampled_then_read_at_the_inlet_with_frequency_in_hz() {
    let sampled = sampled_with(Current::Dc, "Power.Factor,Frequency,Energy.Apparent.Import");

    let read = |measurand| reported(&sampled, measurand)[0].clone();

    let (factor, frequency, apparent) = (
        read("Power.Factor"),
        read("Frequency"),
        read("Energy.Apparent.Import"),
    );
    assert_eq!(factor["value"], 0.99);
    assert!(factor.get("unitOfMeasure").is_none());
    assert_eq!(frequency["value"], 50.0);
    assert_eq!(frequency["unitOfMeasure"]["unit"], "Hz");
    assert_eq!(apparent["unitOfMeasure"]["unit"], "VAh");
    for value in [factor, frequency, apparent] {
        assert_eq!(value["location"], "Inlet");
    }
}

#[test]
fn given_two_periodic_samples_when_the_energy_interval_is_read_then_each_counts_only_its_own_minute()
 {
    let mut run = Run::accepted(86_400);
    let both = "Energy.Active.Import.Register,Energy.Active.Import.Interval";
    configure(&mut run, &[("SampledDataCtrlr.TxUpdatedMeasurands", both)]);
    charging(&mut run, 0);

    for now in [MINUTE, 2 * MINUTE] {
        tick(&mut run, now);
    }

    let readings: Vec<(f64, f64)> = sent(&run, "TransactionEvent")
        .iter()
        .filter(|event| event["triggerReason"] == "MeterValuePeriodic")
        .map(|event| {
            let values = &event["meterValue"][0]["sampledValue"];
            (
                values[0]["value"].as_f64().unwrap(),
                values[1]["value"].as_f64().unwrap(),
            )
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
    assert_eq!(first_interval, first_register);
    assert!((second_interval - (second_register - first_register)).abs() <= 1.0);
}

#[test]
fn given_station_with_a_main_meter_when_the_clock_boundary_passes_then_evse_0_reports_the_grid_without_what_only_an_evse_offers_per_j01_fr_03_fr_04_fr_14()
 {
    let mut run = clock_aligned_two_evses();
    run.station.station.main_meter = true;
    let measurands = "Energy.Active.Import.Register,Current.Offered,Voltage";
    configure(&mut run, &[("AlignedDataCtrlr.Measurands", measurands)]);
    run.input(100_000, Input::Tick);

    tick(&mut run, 900_000);

    let main = sent(&run, "MeterValues")
        .into_iter()
        .find(|sent| sent["evseId"] == 0)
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
fn given_send_during_idle_and_one_charging_evse_when_the_clock_boundary_passes_then_no_clock_values_anywhere_per_j01_fr_20_and_tc_j_06()
 {
    let mut run = clock_aligned_two_evses();
    run.station.station.main_meter = true;
    configure(&mut run, &[("AlignedDataCtrlr.SendDuringIdle", "true")]);
    run.input(100_000, Input::Tick);
    charging(&mut run, 200_000);

    tick(&mut run, 900_000);

    assert!(sent(&run, "MeterValues").is_empty());
    let clock = sent(&run, "TransactionEvent")
        .into_iter()
        .filter(|event| event["triggerReason"] == "MeterValueClock")
        .count();
    assert_eq!(clock, 0);
}

#[test]
fn given_aligned_station_offline_when_the_boundary_passes_then_it_does_not_wake_for_it_again() {
    let mut run = clock_aligned_two_evses();
    run.input(100_000, Input::Tick);
    run.input(200_000, Input::Disconnected);

    run.input(900_000, Input::Tick);

    let deadline = run.station.next_deadline();
    assert!(deadline.is_none_or(|at| at > 900_000), "{deadline:?}");
}

#[test]
fn given_ev_charged_for_10_minutes_unaligned_when_aligned_every_minute_then_the_first_interval_counts_only_its_minute()
 {
    let mut run = Run::accepted(86_400);
    configure(&mut run, &[("SampledDataCtrlr.TxUpdatedInterval", "0")]);
    charging(&mut run, 0);
    tick(&mut run, 10 * MINUTE);
    let both = "Energy.Active.Import.Register,Energy.Active.Import.Interval";
    configure(
        &mut run,
        &[
            ("AlignedDataCtrlr.Measurands", both),
            ("AlignedDataCtrlr.Interval", "60"),
        ],
    );
    tick(&mut run, 10 * MINUTE);

    tick(&mut run, 11 * MINUTE);

    let clock = sent(&run, "TransactionEvent").pop().unwrap();
    assert_eq!(clock["triggerReason"], "MeterValueClock");
    let values = &clock["meterValue"][0]["sampledValue"];
    let (register, interval) = (
        values[0]["value"].as_f64().unwrap(),
        values[1]["value"].as_f64().unwrap(),
    );
    assert!(
        interval > 0.0 && interval < register / 5.0,
        "{interval} of {register}"
    );
}
