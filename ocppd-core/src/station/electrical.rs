use super::Station;
use super::charge::{self, Current, DC_EFFICIENCY, Sample};
use super::jitter;
use serde::Serialize;

const VOLTAGE_NOISE: f64 = 0.005;
const CURRENT_NOISE: f64 = 0.01;
const FREQUENCY_HZ: f64 = 50.0;
const FREQUENCY_NOISE: f64 = 0.001;
const POWER_FACTOR: f64 = 0.99;
pub(super) const QUANTITIES_PER_CONNECTOR: usize = 16;
const FREQUENCY_QUANTITY: usize = 8;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Side {
    Outlet,
    Inlet,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Line {
    pub side: Side,
    pub phase: Option<usize>,
    pub voltage_v: f64,
    pub current_a: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Meter {
    pub register_wh: f64,
    pub power_w: f64,
    pub voltage_v: f64,
    pub current_import_a: f64,
    pub soc: f64,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Grid {
    pub side: Side,
    pub frequency_hz: f64,
    pub power_factor: f64,
    pub active_w: f64,
    efficiency: f64,
}

impl Grid {
    pub fn energy_wh(&self, outlet_wh: f64) -> f64 {
        outlet_wh / self.efficiency
    }

    pub fn reactive(&self, active: f64) -> f64 {
        active * (1.0 / self.power_factor.powi(2) - 1.0).sqrt()
    }

    pub fn apparent(&self, active: f64) -> f64 {
        active / self.power_factor
    }
}

pub fn grid(station: &Station, index: usize, lines: &[Line], now: u64) -> Grid {
    let (side, efficiency) = match station.connectors[index].current {
        Current::Ac => (Side::Outlet, 1.0),
        Current::Dc => (Side::Inlet, DC_EFFICIENCY),
    };
    let quantity = QUANTITIES_PER_CONNECTOR * index + FREQUENCY_QUANTITY;
    Grid {
        side,
        frequency_hz: noisy(station, now, quantity, FREQUENCY_NOISE, FREQUENCY_HZ),
        power_factor: POWER_FACTOR,
        active_w: power_w(lines, side).unwrap_or(0.0),
        efficiency,
    }
}

pub struct MainMeter {
    pub sample: Sample,
    pub lines: Vec<Line>,
    pub grid: Grid,
}

pub fn main_meter(station: &Station, now: u64) -> MainMeter {
    let mut amps = vec![0.0; station.phases as usize];
    let mut register_wh = 0.0;
    for index in 0..station.connectors.len() {
        let sample = station.connectors[index].sample(now);
        let lines = lines(station, index, &sample, now);
        let grid = grid(station, index, &lines, now);
        register_wh += grid.energy_wh(sample.register_wh);
        for line in lines.iter().filter(|line| line.side == grid.side) {
            amps[line.phase.unwrap_or(0)] += line.current_a;
        }
    }
    let lines: Vec<Line> = amps
        .into_iter()
        .enumerate()
        .map(|(phase, current_a)| Line {
            side: Side::Inlet,
            phase: Some(phase),
            voltage_v: station.voltage_v,
            current_a,
        })
        .collect();
    let power_w = power_w(&lines, Side::Inlet).unwrap_or(0.0);
    let quantity = QUANTITIES_PER_CONNECTOR * station.connectors.len() + FREQUENCY_QUANTITY;
    MainMeter {
        sample: Sample {
            register_wh,
            power_w,
            current_a: 0.0,
            voltage_v: station.voltage_v,
            soc: 0.0,
        },
        grid: Grid {
            side: Side::Inlet,
            frequency_hz: noisy(station, now, quantity, FREQUENCY_NOISE, FREQUENCY_HZ),
            power_factor: POWER_FACTOR,
            active_w: power_w,
            efficiency: 1.0,
        },
        lines,
    }
}

pub fn meter(sample: &Sample, lines: &[Line]) -> Meter {
    Meter {
        register_wh: sample.register_wh,
        power_w: sample.power_w,
        voltage_v: lines[0].voltage_v,
        current_import_a: lines[0].current_a,
        soc: sample.soc,
    }
}

pub fn lines(station: &Station, index: usize, sample: &Sample, now: u64) -> Vec<Line> {
    let exact = match station.connectors[index].current {
        Current::Ac => ac_lines(station, index, sample),
        Current::Dc => dc_lines(station, sample),
    };
    let first = QUANTITIES_PER_CONNECTOR * index;
    let measured = exact
        .into_iter()
        .enumerate()
        .map(|(position, line)| {
            let quantity = first + 2 * position;
            Line {
                voltage_v: noisy(station, now, quantity, VOLTAGE_NOISE, line.voltage_v),
                current_a: noisy(station, now, quantity + 1, CURRENT_NOISE, line.current_a),
                ..line
            }
        })
        .collect();
    match station.connectors[index].offered_w() {
        Some(offered_w) => within(measured, offered_w),
        None => measured,
    }
}

fn within(lines: Vec<Line>, offered_w: f64) -> Vec<Line> {
    let scale = |side| {
        power_w(&lines, side)
            .filter(|&watts| watts > offered_w)
            .map_or(1.0, |watts| offered_w / watts)
    };
    let (outlet, inlet) = (scale(Side::Outlet), scale(Side::Inlet));
    lines
        .into_iter()
        .map(|line| Line {
            current_a: line.current_a
                * match line.side {
                    Side::Outlet => outlet,
                    Side::Inlet => inlet,
                },
            ..line
        })
        .collect()
}

pub fn power_w(lines: &[Line], side: Side) -> Option<f64> {
    let mut on_side = lines.iter().filter(|line| line.side == side).peekable();
    on_side.peek()?;
    Some(on_side.map(|line| line.voltage_v * line.current_a).sum())
}

pub fn offered_a(station: &Station, index: usize, sample: &Sample, offered_w: f64) -> f64 {
    match station.connectors[index].current {
        Current::Ac => offered_w / (station.voltage_v * f64::from(station.phases)),
        Current::Dc if sample.voltage_v > 0.0 => {
            (offered_w * DC_EFFICIENCY / sample.voltage_v).min(station.max_output_a)
        }
        Current::Dc => station.max_output_a,
    }
}

fn used_phases(station: &Station, index: usize) -> u32 {
    let supply = station.supply(index);
    match &station.connectors[index].plugged {
        Some(plugged) => charge::ac_phases(&supply, &plugged.ev),
        None => supply.phases,
    }
}

fn ac_lines(station: &Station, index: usize, sample: &Sample) -> Vec<Line> {
    let used = used_phases(station, index);
    let amps = sample.power_w / (station.voltage_v * f64::from(used));
    (0..station.phases)
        .map(|phase| Line {
            side: Side::Outlet,
            phase: Some(phase as usize),
            voltage_v: station.voltage_v,
            current_a: if phase < used { amps } else { 0.0 },
        })
        .collect()
}

fn dc_lines(station: &Station, sample: &Sample) -> Vec<Line> {
    let inlet_a = sample.power_w / DC_EFFICIENCY / (station.voltage_v * f64::from(station.phases));
    let outlet = Line {
        side: Side::Outlet,
        phase: None,
        voltage_v: sample.voltage_v,
        current_a: sample.current_a,
    };
    let inlet = (0..station.phases).map(|phase| Line {
        side: Side::Inlet,
        phase: Some(phase as usize),
        voltage_v: station.voltage_v,
        current_a: inlet_a,
    });
    std::iter::once(outlet).chain(inlet).collect()
}

pub(super) fn noisy(
    station: &Station,
    now: u64,
    quantity: usize,
    amplitude: f64,
    value: f64,
) -> f64 {
    if !station.jitter {
        return value;
    }
    let salt = now.wrapping_mul(4096).wrapping_add(quantity as u64);
    value * (1.0 + amplitude * (2.0 * jitter::fraction(&station.id, salt) - 1.0))
}

#[cfg(test)]
#[path = "electrical.test.rs"]
mod tests;
