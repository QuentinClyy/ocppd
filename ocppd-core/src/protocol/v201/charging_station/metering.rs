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
const MEASURANDS: &str = "Current.Export,Current.Import,Current.Offered,Energy.Active.Export.Register,Energy.Active.Import.Register,Energy.Reactive.Export.Register,Energy.Reactive.Import.Register,Energy.Active.Export.Interval,Energy.Active.Import.Interval,Energy.Active.Net,Energy.Reactive.Export.Interval,Energy.Reactive.Import.Interval,Energy.Reactive.Net,Energy.Apparent.Net,Energy.Apparent.Import,Energy.Apparent.Export,Frequency,Power.Active.Export,Power.Active.Import,Power.Factor,Power.Offered,Power.Reactive.Export,Power.Reactive.Import,Voltage";

pub fn measurands(current: Current) -> String {
    match current {
        Current::Ac => MEASURANDS.into(),
        Current::Dc => format!("{MEASURANDS},SoC"),
    }
}

const LINES: [(Phase, Phase); 3] = [
    (Phase::L1, Phase::L1N),
    (Phase::L2, Phase::L2N),
    (Phase::L3, Phase::L3N),
];

struct Reading {
    sample: Sample,
    lines: Vec<Line>,
    grid: Grid,
    interval_wh: f64,
    context: ReadingContext,
}

impl ChargingStation {
    pub(super) fn aligned_tick(&mut self, out: &mut Vec<Output>, now: u64) {
        let Some(interval) = self.interval_ms(ALIGNED_DATA_CTRLR, INTERVAL) else {
            self.next_aligned = None;
            return;
        };
        let next = *self
            .next_aligned
            .get_or_insert(now - now % interval + interval);
        if now < next {
            return;
        }
        self.next_aligned = Some(now - now % interval + interval);
        for index in 0..self.station.connectors.len() {
            let measurands = (ALIGNED_DATA_CTRLR, MEASURANDS_VARIABLE);
            let sample = self.meter_value(now, index, measurands, ReadingContext::SampleClock);
            self.aligned_wh[index] = self.station.connectors[index].sample(now).register_wh;
            let Some(sample) = sample else {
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

    pub(super) fn meter_value(
        &self,
        now: u64,
        index: usize,
        measurands: (&str, &str),
        context: ReadingContext,
    ) -> Option<MeterValue> {
        let (component, variable) = measurands;
        let list = self
            .device_model
            .value(component, variable)
            .unwrap_or_default();
        let sample = self.station.connectors[index].sample(now);
        let lines = electrical::lines(&self.station, index, &sample, now);
        let since_wh = self.interval_from(index, measurands);
        let reading = Reading {
            grid: electrical::grid(&self.station, index, &lines, now),
            interval_wh: since_wh.map_or(0.0, |wh| (sample.register_wh - wh).max(0.0)),
            lines,
            sample,
            context,
        };
        let sampled: Vec<SampledValue> = list
            .split(',')
            .filter_map(|name| serde_json::from_value(Value::String(name.to_owned())).ok())
            .flat_map(|measurand| self.sampled(index, measurand, &reading))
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

    fn sampled(&self, index: usize, measurand: Measurand, reading: &Reading) -> Vec<SampledValue> {
        let connector = &self.station.connectors[index];
        let (sample, grid) = (&reading.sample, &reading.grid);
        let value =
            |value: f64, phase: Option<Phase>, side: Side, unit: Option<&str>| SampledValue {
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
        let at =
            |side, number: f64, places, unit| vec![value(round(number, places), None, side, unit)];
        let (outlet, grid_side) = (Side::Outlet, grid.side);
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
        let reactive_wh = |outlet_wh| grid.reactive(grid.energy_wh(outlet_wh));
        let apparent_wh = |outlet_wh| grid.apparent(grid.energy_wh(outlet_wh));
        let offered = connector.offered_w();
        match measurand {
            Measurand::EnergyActiveImportRegister | Measurand::EnergyActiveNet => {
                at(outlet, register_wh, 0, Some("Wh"))
            }
            Measurand::EnergyActiveImportInterval => at(outlet, reading.interval_wh, 0, Some("Wh")),
            Measurand::EnergyActiveExportRegister | Measurand::EnergyActiveExportInterval => {
                at(outlet, 0.0, 0, Some("Wh"))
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
                .filter_map(|side| {
                    electrical::power_w(&reading.lines, side).map(|watts| (side, watts))
                })
                .flat_map(|(side, watts)| at(side, watts, 0, Some("W")))
                .collect(),
            Measurand::PowerActiveExport => at(outlet, 0.0, 0, Some("W")),
            Measurand::PowerReactiveImport => {
                at(grid_side, grid.reactive(grid.active_w), 0, Some("var"))
            }
            Measurand::PowerReactiveExport => at(grid_side, 0.0, 0, Some("var")),
            Measurand::PowerFactor => at(grid_side, grid.power_factor, 2, None),
            Measurand::Frequency => at(grid_side, grid.frequency_hz, 2, Some("Hz")),
            Measurand::PowerOffered => {
                offered.map_or(Vec::new(), |watts| at(outlet, watts, 0, Some("W")))
            }
            Measurand::CurrentOffered => offered
                .map(|watts| electrical::offered_a(&self.station, index, sample, watts))
                .map_or(Vec::new(), |amps| at(outlet, amps, 1, Some("A"))),
            Measurand::CurrentImport => per_line(line_phase, |line| line.current_a, "A"),
            Measurand::CurrentExport => per_line(line_phase, |_| 0.0, "A"),
            Measurand::Voltage => per_line(neutral_phase, |line| line.voltage_v, "V"),
            Measurand::SoC if connector.plugged.is_some() => {
                at(outlet, sample.soc * 100.0, 1, Some("Percent"))
            }
            Measurand::SoC => Vec::new(),
        }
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
