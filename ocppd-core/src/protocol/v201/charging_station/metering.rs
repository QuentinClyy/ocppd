use super::ChargingStation;
use crate::api::io::Output;
use crate::protocol::v201::messages::datatypes::meter_value::{
    Location, Measurand, MeterValue, Phase, ReadingContext, SampledValue, UnitOfMeasure,
};
use crate::protocol::v201::messages::meter_values::MeterValuesRequest;
use crate::protocol::v201::messages::transaction::{TransactionEventType, TriggerReason};
use crate::station::charge::{Current, Sample};
use crate::station::electrical::{self, Grid, Line, Side};
use crate::wire::ci_string::CiString;
use crate::wire::date_time::DateTime;
use serde_json::{Value, json};

pub const SAMPLED_DATA_CTRLR: &str = "SampledDataCtrlr";
pub const ALIGNED_DATA_CTRLR: &str = "AlignedDataCtrlr";
pub const TX_ENDED_MEASURANDS: &str = "TxEndedMeasurands";
pub const INTERVAL: &str = "Interval";
pub const MEASURANDS_VARIABLE: &str = "Measurands";
pub const SEND_DURING_IDLE: &str = "SendDuringIdle";
const DC_MEASURANDS: &str = "Current.Export,Current.Import,Current.Offered,Energy.Active.Export.Register,Energy.Active.Import.Register,Energy.Reactive.Export.Register,Energy.Reactive.Import.Register,Energy.Active.Export.Interval,Energy.Active.Import.Interval,Energy.Active.Net,Energy.Reactive.Export.Interval,Energy.Reactive.Import.Interval,Energy.Reactive.Net,Energy.Apparent.Net,Energy.Apparent.Import,Energy.Apparent.Export,Frequency,Power.Active.Export,Power.Active.Import,Power.Factor,Power.Offered,Power.Reactive.Export,Power.Reactive.Import,Voltage,SoC";
const AC_MEASURANDS: &str = DC_MEASURANDS.split_at(DC_MEASURANDS.len() - ",SoC".len()).0;

pub fn measurands(current: Current) -> &'static str {
    match current {
        Current::Ac => AC_MEASURANDS,
        Current::Dc => DC_MEASURANDS,
    }
}

const LINES: [(Phase, Phase); 3] = [
    (Phase::L1, Phase::L1N),
    (Phase::L2, Phase::L2N),
    (Phase::L3, Phase::L3N),
];

struct Reading {
    sample: Sample,
    side: Side,
    lines: Vec<Line>,
    grid: Grid,
    interval_wh: f64,
    offered_w: Option<f64>,
    offered_a: Option<f64>,
    soc: Option<f64>,
    context: ReadingContext,
}

impl ChargingStation {
    pub(super) fn aligned_tick(&mut self, out: &mut Vec<Output>, now: u64) {
        let Some(interval) = self.interval_ms(ALIGNED_DATA_CTRLR, INTERVAL) else {
            self.next_aligned = None;
            return;
        };
        let Some(next) = self.next_aligned else {
            self.restart_aligned(now);
            self.next_aligned = Some(now - now % interval + interval);
            return;
        };
        if now < next {
            return;
        }
        self.next_aligned = Some(now - now % interval + interval);
        let busy = self
            .sessions
            .iter()
            .any(|session| session.transaction.is_some());
        let idle_only = self
            .device_model
            .value(ALIGNED_DATA_CTRLR, SEND_DURING_IDLE)
            == Some("true");
        let silent = busy && idle_only;
        if self.station.main_meter {
            let main = self.main_meter_value(now);
            self.main_aligned_wh = electrical::main_meter(&self.station, now)
                .sample
                .register_wh;
            if let Some(sample) = main.filter(|_| !silent) {
                let request = MeterValuesRequest {
                    evse_id: 0,
                    meter_value: vec![sample],
                };
                self.outbox.push("MeterValues", 0, json!(request));
            }
        }
        for index in 0..self.station.connectors.len() {
            let measurands = (ALIGNED_DATA_CTRLR, MEASURANDS_VARIABLE);
            let sample = self.meter_value(now, index, measurands, ReadingContext::SampleClock);
            self.aligned_wh[index] = self.station.connectors[index].sample(now).register_wh;
            let Some(sample) = sample.filter(|_| !silent) else {
                continue;
            };
            let evse_id = index as u32 + 1;
            match self.sessions[index].transaction {
                Some(_) => {
                    let updated = TransactionEventType::Updated;
                    let trigger = TriggerReason::MeterValueClock;
                    self.send_transaction_event(out, now, index, updated, trigger, vec![sample]);
                }
                None => {
                    let request = MeterValuesRequest {
                        evse_id,
                        meter_value: vec![sample],
                    };
                    self.outbox.push("MeterValues", evse_id, json!(request));
                }
            }
        }
    }

    fn restart_aligned(&mut self, now: u64) {
        for index in 0..self.station.connectors.len() {
            self.aligned_wh[index] = self.station.connectors[index].sample(now).register_wh;
        }
        self.main_aligned_wh = electrical::main_meter(&self.station, now)
            .sample
            .register_wh;
    }

    pub(super) fn meter_value(
        &self,
        now: u64,
        index: usize,
        measurands: (&str, &str),
        context: ReadingContext,
    ) -> Option<MeterValue> {
        let connector = &self.station.connectors[index];
        let sample = connector.sample(now);
        let lines = electrical::lines(&self.station, index, &sample, now);
        let since_wh = self.interval_from(index, measurands);
        let offered_w = connector.offered_w();
        let reading = Reading {
            grid: electrical::grid(&self.station, index, &lines, now),
            interval_wh: since_wh.map_or(0.0, |wh| (sample.register_wh - wh).max(0.0)),
            side: Side::Outlet,
            offered_w,
            offered_a: offered_w
                .map(|watts| electrical::offered_a(&self.station, index, &sample, watts)),
            soc: connector.plugged.as_ref().map(|_| sample.soc),
            lines,
            sample,
            context,
        };
        self.measured(now, measurands, &reading)
    }

    fn main_meter_value(&self, now: u64) -> Option<MeterValue> {
        let main = electrical::main_meter(&self.station, now);
        let reading = Reading {
            interval_wh: (main.sample.register_wh - self.main_aligned_wh).max(0.0),
            sample: main.sample,
            side: Side::Inlet,
            lines: main.lines,
            grid: main.grid,
            offered_w: None,
            offered_a: None,
            soc: None,
            context: ReadingContext::SampleClock,
        };
        self.measured(now, (ALIGNED_DATA_CTRLR, MEASURANDS_VARIABLE), &reading)
    }

    fn measured(
        &self,
        now: u64,
        measurands: (&str, &str),
        reading: &Reading,
    ) -> Option<MeterValue> {
        let (component, variable) = measurands;
        let list = self
            .device_model
            .value(component, variable)
            .unwrap_or_default();
        let sampled: Vec<SampledValue> = list
            .split(',')
            .filter_map(|name| serde_json::from_value(Value::String(name.to_owned())).ok())
            .flat_map(|measurand| sampled(measurand, reading))
            .collect();
        (!sampled.is_empty()).then_some(MeterValue {
            sampled_value: sampled,
            timestamp: DateTime { unix_ms: now },
        })
    }

    pub(super) fn interval_ms(&self, component: &str, variable: &str) -> Option<u64> {
        let seconds = self.device_model.number(component, variable)?;
        Some(seconds * 1000).filter(|&ms| ms > 0)
    }
}

fn sampled(measurand: Measurand, reading: &Reading) -> Vec<SampledValue> {
    let (sample, grid) = (&reading.sample, &reading.grid);
    let value = |value: f64, phase: Option<Phase>, side: Side, unit: Option<&str>| SampledValue {
        value,
        context: Some(reading.context),
        measurand: Some(measurand),
        phase,
        location: Some(location(side)),
        signed_meter_value: None,
        unit_of_measure: unit.map(|unit| UnitOfMeasure {
            unit: CiString::new(unit).ok(),
            multiplier: None,
        }),
    };
    let round =
        |number: f64, places: i32| (number * 10f64.powi(places)).round() / 10f64.powi(places);
    let at = |side, number: f64, places, unit| vec![value(round(number, places), None, side, unit)];
    let (meter, grid_side) = (reading.side, grid.side);
    let per_line = |phase_of: fn(usize) -> Phase, read: fn(&Line) -> f64, unit| {
        reading
            .lines
            .iter()
            .map(|line| {
                let phase = line.phase.map(phase_of);
                value(round(read(line), 1), phase, line.side, Some(unit))
            })
            .collect()
    };
    let register_wh = sample.register_wh;
    let reactive_wh = |meter_wh| grid.reactive(grid.energy_wh(meter_wh));
    let apparent_wh = |meter_wh| grid.apparent(grid.energy_wh(meter_wh));
    let maybe = |number: Option<f64>, places, unit| {
        number.map_or(Vec::new(), |number| at(meter, number, places, Some(unit)))
    };
    match measurand {
        Measurand::EnergyActiveImportRegister | Measurand::EnergyActiveNet => {
            at(meter, register_wh, 0, Some("Wh"))
        }
        Measurand::EnergyActiveImportInterval => at(meter, reading.interval_wh, 0, Some("Wh")),
        Measurand::EnergyActiveExportRegister | Measurand::EnergyActiveExportInterval => {
            at(meter, 0.0, 0, Some("Wh"))
        }
        Measurand::EnergyReactiveImportRegister | Measurand::EnergyReactiveNet => {
            at(grid_side, reactive_wh(register_wh), 0, Some("varh"))
        }
        Measurand::EnergyReactiveImportInterval => {
            at(grid_side, reactive_wh(reading.interval_wh), 0, Some("varh"))
        }
        Measurand::EnergyReactiveExportRegister | Measurand::EnergyReactiveExportInterval => {
            at(grid_side, 0.0, 0, Some("varh"))
        }
        Measurand::EnergyApparentImport | Measurand::EnergyApparentNet => {
            at(grid_side, apparent_wh(register_wh), 0, Some("VAh"))
        }
        Measurand::EnergyApparentExport => at(grid_side, 0.0, 0, Some("VAh")),
        Measurand::PowerActiveImport => [Side::Outlet, Side::Inlet]
            .into_iter()
            .filter_map(|side| electrical::power_w(&reading.lines, side).map(|watts| (side, watts)))
            .flat_map(|(side, watts)| at(side, watts, 0, Some("W")))
            .collect(),
        Measurand::PowerActiveExport => at(meter, 0.0, 0, Some("W")),
        Measurand::PowerReactiveImport => {
            at(grid_side, grid.reactive(grid.active_w), 0, Some("var"))
        }
        Measurand::PowerReactiveExport => at(grid_side, 0.0, 0, Some("var")),
        Measurand::PowerFactor => at(grid_side, grid.power_factor, 2, None),
        Measurand::Frequency => at(grid_side, grid.frequency_hz, 2, Some("Hz")),
        Measurand::PowerOffered => maybe(reading.offered_w, 0, "W"),
        Measurand::CurrentOffered => maybe(reading.offered_a, 1, "A"),
        Measurand::CurrentImport => per_line(line_phase, |line| line.current_a, "A"),
        Measurand::CurrentExport => per_line(line_phase, |_| 0.0, "A"),
        Measurand::Voltage => per_line(neutral_phase, |line| line.voltage_v, "V"),
        Measurand::SoC => maybe(reading.soc.map(|soc| soc * 100.0), 1, "Percent"),
    }
}

fn line_phase(phase: usize) -> Phase {
    LINES[phase].0
}

fn neutral_phase(phase: usize) -> Phase {
    LINES[phase].1
}

fn location(side: Side) -> Location {
    match side {
        Side::Outlet => Location::Outlet,
        Side::Inlet => Location::Inlet,
    }
}

#[cfg(test)]
#[path = "metering.test.rs"]
mod tests;
