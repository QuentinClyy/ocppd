use super::Station;
use super::charge::Sample;
use super::electrical::{QUANTITIES_PER_CONNECTOR, noisy};

const AMBIENT_C: f64 = 25.0;
const FULL_LOAD_RISE_C: f64 = 20.0;
const TEMPERATURE_NOISE: f64 = 0.01;
const TEMPERATURE_QUANTITY: usize = 9;
const FULL_LOAD_FAN_RPM: f64 = 3000.0;

pub fn temperature_c(station: &Station, index: usize, sample: &Sample, now: u64) -> f64 {
    let celsius = AMBIENT_C + FULL_LOAD_RISE_C * load(station, sample);
    let quantity = QUANTITIES_PER_CONNECTOR * index + TEMPERATURE_QUANTITY;
    noisy(station, now, quantity, TEMPERATURE_NOISE, celsius)
}

pub fn fan_rpm(station: &Station, sample: &Sample) -> f64 {
    FULL_LOAD_FAN_RPM * load(station, sample)
}

fn load(station: &Station, sample: &Sample) -> f64 {
    (sample.power_w / station.limit_w()).clamp(0.0, 1.0)
}

#[cfg(test)]
#[path = "body.test.rs"]
mod tests;
