use crate::protocol::v16::messages::datatypes::meter_value::{
    Location, Measurand, MeterValue, Phase, ReadingContext, SampledValue, UnitOfMeasure,
};
use crate::station::charge::Sample;
use crate::station::electrical::{self, Grid, Line, Side};
use crate::wire::date_time::DateTime;

const LINES: [(Phase, Phase); 3] = [
    (Phase::L1, Phase::L1N),
    (Phase::L2, Phase::L2N),
    (Phase::L3, Phase::L3N),
];

pub struct Reading {
    pub sample: Sample,
    pub side: Side,
    pub lines: Vec<Line>,
    pub grid: Grid,
    pub temperature_c: Option<f64>,
    pub fan_rpm: Option<f64>,
    pub offered_w: Option<f64>,
    pub offered_a: Option<f64>,
    pub soc: Option<f64>,
    pub interval_wh: f64,
    pub context: ReadingContext,
}

pub fn meter_value(now: u64, reading: &Reading, measurands: &[Measurand]) -> MeterValue {
    MeterValue {
        timestamp: DateTime { unix_ms: now },
        sampled_value: measurands
            .iter()
            .flat_map(|&measurand| sampled(measurand, reading))
            .collect(),
    }
}

fn sampled(measurand: Measurand, reading: &Reading) -> Vec<SampledValue> {
    let value = |value: String, phase, side, unit| SampledValue {
        value,
        context: Some(reading.context),
        format: None,
        measurand: Some(measurand),
        phase,
        location: Some(location(side)),
        unit,
    };
    let at = |side, number: f64, places: usize, unit| {
        vec![value(format!("{number:.places$}"), None, side, unit)]
    };
    let (meter, grid) = (reading.side, reading.grid.side);
    let body = |number: Option<f64>, places: usize, unit| {
        let text = |number: f64| format!("{number:.places$}");
        number
            .map(|number| SampledValue {
                location: Some(Location::Body),
                ..value(text(number), None, meter, unit)
            })
            .into_iter()
            .collect()
    };
    let maybe = |number: Option<f64>, places: usize, unit| {
        number.map_or(Vec::new(), |number| at(meter, number, places, Some(unit)))
    };
    let per_line = |phase_of: fn(usize) -> Phase, read: fn(&Line) -> f64, unit| {
        reading
            .lines
            .iter()
            .map(|line| {
                let phase = line.phase.map(phase_of);
                value(format!("{:.1}", read(line)), phase, line.side, Some(unit))
            })
            .collect()
    };
    let (register_wh, interval_wh) = (reading.sample.register_wh, reading.interval_wh);
    let reactive_wh = |meter_wh| reading.grid.reactive(reading.grid.energy_wh(meter_wh));
    match measurand {
        Measurand::EnergyActiveImportRegister => at(meter, register_wh, 0, Some(UnitOfMeasure::Wh)),
        Measurand::EnergyActiveImportInterval => at(meter, interval_wh, 0, Some(UnitOfMeasure::Wh)),
        Measurand::EnergyActiveExportRegister | Measurand::EnergyActiveExportInterval => {
            at(meter, 0.0, 0, Some(UnitOfMeasure::Wh))
        }
        Measurand::EnergyReactiveImportRegister => {
            at(grid, reactive_wh(register_wh), 0, Some(UnitOfMeasure::Varh))
        }
        Measurand::EnergyReactiveImportInterval => {
            at(grid, reactive_wh(interval_wh), 0, Some(UnitOfMeasure::Varh))
        }
        Measurand::EnergyReactiveExportRegister | Measurand::EnergyReactiveExportInterval => {
            at(grid, 0.0, 0, Some(UnitOfMeasure::Varh))
        }
        Measurand::PowerActiveImport => [Side::Outlet, Side::Inlet]
            .into_iter()
            .filter_map(|side| electrical::power_w(&reading.lines, side).map(|watts| (side, watts)))
            .flat_map(|(side, watts)| at(side, watts, 0, Some(UnitOfMeasure::W)))
            .collect(),
        Measurand::PowerActiveExport => at(meter, 0.0, 0, Some(UnitOfMeasure::W)),
        Measurand::PowerReactiveImport => {
            let var = reading.grid.reactive(reading.grid.active_w);
            at(grid, var, 0, Some(UnitOfMeasure::Var))
        }
        Measurand::PowerReactiveExport => at(grid, 0.0, 0, Some(UnitOfMeasure::Var)),
        Measurand::PowerFactor => at(grid, reading.grid.power_factor, 2, None),
        Measurand::Frequency => at(grid, reading.grid.frequency_hz, 2, None),
        Measurand::PowerOffered => maybe(reading.offered_w, 0, UnitOfMeasure::W),
        Measurand::CurrentOffered => maybe(reading.offered_a, 1, UnitOfMeasure::A),
        Measurand::CurrentImport => per_line(line_phase, |line| line.current_a, UnitOfMeasure::A),
        Measurand::CurrentExport => per_line(line_phase, |_| 0.0, UnitOfMeasure::A),
        Measurand::Voltage => per_line(neutral_phase, |line| line.voltage_v, UnitOfMeasure::V),
        Measurand::Temperature => body(reading.temperature_c, 1, Some(UnitOfMeasure::Celsius)),
        Measurand::Rpm => body(reading.fan_rpm, 0, None),
        Measurand::SoC => maybe(
            reading.soc.map(|soc| soc * 100.0),
            1,
            UnitOfMeasure::Percent,
        ),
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
#[path = "meter_values.test.rs"]
mod tests;
