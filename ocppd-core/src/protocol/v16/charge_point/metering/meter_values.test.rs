use crate::api::event::LinkEvent;
use crate::api::intent::EvSpec;
use crate::api::intent::Intent;
use crate::api::io::Input;
use crate::fixtures::v16::fake_csms::{Csms, MINUTE, authorize, register};
use crate::protocol::v16::event::EventKind;
use crate::protocol::v16::messages::availability::ChargePointStatus;
use crate::station::connector::Cable;
use serde_json::{Value, json};

fn three_minutes() -> Csms {
    let mut csms = Csms::charging(0, EvSpec::default());
    for minute in 1..=3 {
        csms.input(minute * MINUTE, Input::Tick);
    }
    csms
}

fn first_sample() -> Value {
    let mut csms = Csms::charging(0, EvSpec::default());
    csms.input(MINUTE, Input::Tick);
    csms.sent("MeterValues")[0]["meterValue"][0]["sampledValue"].clone()
}

fn per_phase(sampled: &Value, measurand: &str) -> Vec<(String, String)> {
    sampled
        .as_array()
        .unwrap()
        .iter()
        .filter(|value| value["measurand"] == measurand)
        .map(|value| {
            (
                value["phase"].as_str().unwrap().into(),
                value["value"].as_str().unwrap().into(),
            )
        })
        .collect()
}

fn small_battery() -> Csms {
    let small = EvSpec {
        capacity_kwh: 0.5,
        soc: 0.99,
        ..EvSpec::default()
    };
    Csms::charging(0, small)
}

#[test]
fn given_charging_ev_when_meter_values_sent_then_due_every_minute() {
    let mut csms = Csms::charging(0, EvSpec::default());

    let deadlines: Vec<Option<u64>> = (1..=3)
        .map(|minute| {
            let deadline = csms.charge_point.next_deadline();
            csms.input(minute * MINUTE, Input::Tick);
            deadline
        })
        .collect();

    assert_eq!(
        deadlines,
        vec![Some(MINUTE), Some(2 * MINUTE), Some(3 * MINUTE)]
    );
}

#[test]
fn given_three_minutes_of_charging_when_meter_values_read_then_the_register_grows() {
    let csms = three_minutes();

    let registers: Vec<f64> = csms.sent("MeterValues").iter().map(register).collect();

    assert_eq!(registers, vec![183.0, 367.0, 550.0]);
}

#[test]
fn given_charging_ev_when_first_meter_values_sent_then_power_sampled_periodically_at_the_outlet() {
    let sampled = first_sample();

    let power = &sampled[1];

    assert_eq!(
        power,
        &json!({"value": "11000", "context": "Sample.Periodic",
        "measurand": "Power.Active.Import", "location": "Outlet", "unit": "W"})
    );
}

#[test]
fn given_charging_ev_when_first_meter_values_sent_then_current_and_voltage_per_phase() {
    let sampled = first_sample();

    let readings = [
        per_phase(&sampled, "Current.Import"),
        per_phase(&sampled, "Voltage"),
    ];

    let amps = |phase: &str| (phase.to_string(), "15.9".to_string());
    let volts = |phase: &str| (phase.to_string(), "230.0".to_string());
    assert_eq!(readings[0], vec![amps("L1"), amps("L2"), amps("L3")]);
    assert_eq!(
        readings[1],
        vec![volts("L1-N"), volts("L2-N"), volts("L3-N")]
    );
}

#[test]
fn given_charging_ev_when_interval_and_offered_measurands_configured_then_accepted() {
    let mut csms = Csms::charging(0, EvSpec::default());
    let measurands = "Energy.Active.Import.Interval,Power.Offered,Current.Offered";

    let status = csms.configure(0, "MeterValuesSampledData", measurands);

    assert_eq!(status, "Accepted");
}

#[test]
fn given_interval_and_offered_measurands_when_two_samples_sent_then_interval_energy_and_offered_limits()
 {
    let mut csms = Csms::charging(0, EvSpec::default());
    let measurands = "Energy.Active.Import.Interval,Power.Offered,Current.Offered";
    csms.configure(0, "MeterValuesSampledData", measurands);

    csms.input(MINUTE, Input::Tick);
    csms.input(2 * MINUTE, Input::Tick);

    let values: Vec<Vec<String>> = csms
        .sent("MeterValues")
        .iter()
        .map(|sent| {
            let sampled = sent["meterValue"][0]["sampledValue"].as_array().unwrap();
            sampled
                .iter()
                .map(|value| value["value"].as_str().unwrap().to_string())
                .collect()
        })
        .collect();
    assert_eq!(
        values,
        vec![vec!["183", "22080", "32.0"], vec!["183", "22080", "32.0"]]
    );
}

#[test]
fn given_nearly_full_battery_when_charging_then_due_to_finish_before_the_first_sample() {
    let csms = small_battery();

    let finish = csms.charge_point.next_deadline().unwrap();

    assert!(
        finish < MINUTE,
        "finish {finish} comes before the first sample"
    );
}

#[test]
fn given_nearly_full_battery_when_the_finish_time_comes_then_suspended_ev_and_next_sample_due() {
    let mut csms = small_battery();
    let finish = csms.charge_point.next_deadline().unwrap();

    csms.input(finish, Input::Tick);

    assert_eq!(
        csms.statuses().last(),
        Some(&ChargePointStatus::SuspendedEv)
    );
    assert_eq!(csms.charge_point.next_deadline(), Some(MINUTE));
}

#[test]
fn given_dc_station_when_precharge_ends_then_charging_reported_without_waiting_for_a_sample() {
    let mut csms = Csms::booted();
    csms.charge_point.station.connectors[0].current = crate::station::charge::Current::Dc;
    let ev = EvSpec::default();
    csms.intent(0, Intent::PlugIn { connector: 1, ev });
    csms.intent(0, authorize("TAG1"));
    csms.answer(0, json!({"idTagInfo": {"status": "Accepted"}}));
    let accepted = json!({"idTagInfo": {"status": "Accepted"}, "transactionId": 42});
    csms.answer(0, accepted);
    let precharging = csms.sent("StatusNotification").pop().unwrap();

    let deadline = csms.charge_point.next_deadline();
    csms.input(5_001, Input::Tick);
    let charging = csms.sent("StatusNotification").pop().unwrap();

    assert_eq!(precharging["status"], "SuspendedEV");
    assert_eq!(deadline, Some(5_001));
    assert_eq!(charging["status"], "Charging");
    assert_ne!(csms.charge_point.next_deadline(), Some(5_001));
}

#[test]
fn given_charging_ac_ev_when_sampled_then_the_meter_sample_carries_the_outlet_voltage_and_current()
{
    let mut csms = Csms::charging(0, EvSpec::default());

    csms.input(MINUTE, Input::Tick);

    let electrical = csms.events.iter().find_map(|kind| match kind {
        EventKind::MeterSample { meter, .. } => Some((meter.voltage_v, meter.current_import_a)),
        _ => None,
    });
    let (voltage_v, current_import_a) = electrical.unwrap();
    assert_eq!(voltage_v, 230.0);
    assert!(current_import_a > 0.0, "{current_import_a}");
}

const AC_SUPPORTED: [&str; 20] = [
    "Energy.Active.Export.Register",
    "Energy.Active.Import.Register",
    "Energy.Reactive.Export.Register",
    "Energy.Reactive.Import.Register",
    "Energy.Active.Export.Interval",
    "Energy.Active.Import.Interval",
    "Energy.Reactive.Export.Interval",
    "Energy.Reactive.Import.Interval",
    "Power.Active.Export",
    "Power.Active.Import",
    "Power.Offered",
    "Power.Reactive.Export",
    "Power.Reactive.Import",
    "Power.Factor",
    "Current.Import",
    "Current.Export",
    "Current.Offered",
    "Voltage",
    "Frequency",
    "Temperature",
];

fn sampled_with(measurands: &str) -> Value {
    let mut csms = Csms::charging(0, EvSpec::default());
    csms.configure(0, "MeterValuesSampledData", measurands);
    csms.input(MINUTE, Input::Tick);
    csms.sent("MeterValues")[0]["meterValue"][0]["sampledValue"].clone()
}

fn reported(sampled: &Value, measurand: &str) -> Vec<Value> {
    sampled
        .as_array()
        .unwrap()
        .iter()
        .filter(|value| value["measurand"] == measurand)
        .cloned()
        .collect()
}

#[test]
fn given_every_ac_measurand_configured_when_sampled_then_each_is_reported() {
    let status = Csms::charging(0, EvSpec::default()).configure(
        0,
        "MeterValuesSampledData",
        &AC_SUPPORTED.join(","),
    );

    let sampled = sampled_with(&AC_SUPPORTED.join(","));

    assert_eq!(status, "Accepted");
    let missing: Vec<_> = AC_SUPPORTED
        .iter()
        .filter(|measurand| reported(&sampled, measurand).is_empty())
        .collect();
    assert!(missing.is_empty(), "{missing:?}");
}

#[test]
fn given_charging_ac_ev_when_grid_measurands_sampled_then_power_factor_frequency_and_reactive_power_at_the_outlet()
 {
    let sampled = sampled_with("Power.Factor,Frequency,Power.Reactive.Import");

    let values: Vec<(String, String)> = sampled
        .as_array()
        .unwrap()
        .iter()
        .map(|value| {
            let text = value["value"].as_str().unwrap().to_string();
            (text, value["location"].as_str().unwrap().to_string())
        })
        .collect();

    assert_eq!(values[0], ("0.99".into(), "Outlet".into()));
    assert_eq!(values[1], ("50.00".into(), "Outlet".into()));
    let var: f64 = values[2].0.parse().unwrap();
    assert!(var > 0.0, "{var}");
    assert_eq!(values[2].1, "Outlet");
}

#[test]
fn given_charging_ev_when_export_measurands_sampled_then_nothing_flows_back() {
    let sampled = sampled_with("Energy.Active.Export.Register,Power.Active.Export,Current.Export");

    let values: Vec<&str> = sampled
        .as_array()
        .unwrap()
        .iter()
        .map(|value| value["value"].as_str().unwrap())
        .collect();

    assert_eq!(values, vec!["0", "0", "0.0", "0.0", "0.0"]);
}

#[test]
fn given_charging_ev_when_temperature_sampled_then_read_inside_the_station_in_celsius() {
    let sampled = sampled_with("Temperature");

    let temperature = &reported(&sampled, "Temperature")[0];

    assert_eq!(temperature["location"], "Body");
    assert_eq!(temperature["unit"], "Celsius");
    let celsius: f64 = temperature["value"].as_str().unwrap().parse().unwrap();
    assert!((25.0..=45.0).contains(&celsius), "{celsius}");
}

#[test]
fn given_charging_when_the_ev_suspends_then_suspended_ev_with_the_energy_kept() {
    let mut csms = Csms::charging(0, EvSpec::default());

    csms.intent(MINUTE, Intent::SuspendEv { connector: 1 });
    csms.input(2 * MINUTE, Input::Tick);

    assert_eq!(
        csms.statuses().last(),
        Some(&ChargePointStatus::SuspendedEv)
    );
    let samples = csms.sent("MeterValues");
    let last = samples.last().unwrap();
    assert!(register(last) > 0.0, "{last}");
}

#[test]
fn given_suspended_ev_when_resumed_then_charging() {
    let mut csms = Csms::charging(0, EvSpec::default());
    csms.intent(MINUTE, Intent::SuspendEv { connector: 1 });

    csms.intent(2 * MINUTE, Intent::ResumeEv { connector: 1 });

    assert_eq!(csms.statuses().last(), Some(&ChargePointStatus::Charging));
}

#[test]
fn given_nothing_plugged_when_the_ev_suspends_then_rejected() {
    let mut csms = Csms::booted();

    csms.intent(0, Intent::SuspendEv { connector: 1 });

    assert!(csms.events.iter().any(|kind| matches!(
        kind,
        EventKind::Link(LinkEvent::IntentRejected { reason, .. }) if reason == "nothing plugged in"
    )));
}

#[test]
fn given_charging_when_the_car_unplugs_then_stopped_and_finishing_until_the_cable_leaves() {
    let mut csms = Csms::charging(0, EvSpec::default());
    csms.charge_point.station.connectors[0].cable = Cable::Socket;

    csms.intent(MINUTE, Intent::UnplugEv { connector: 1 });

    assert_eq!(csms.sent("StopTransaction")[0]["reason"], "EVDisconnected");
    assert_eq!(csms.statuses().last(), Some(&ChargePointStatus::Finishing));
    csms.intent(2 * MINUTE, Intent::Unplug { connector: 1 });
    assert_eq!(csms.statuses().last(), Some(&ChargePointStatus::Available));
}

#[test]
fn given_a_fixed_cable_when_the_car_unplugs_then_stopped_and_available() {
    let mut csms = Csms::charging(0, EvSpec::default());

    csms.intent(MINUTE, Intent::UnplugEv { connector: 1 });

    assert_eq!(csms.sent("StopTransaction")[0]["reason"], "EVDisconnected");
    assert_eq!(csms.statuses().last(), Some(&ChargePointStatus::Available));
}
