use super::*;
use crate::fixtures::v16::raw::station;

fn drawing(power_w: f64) -> Sample {
    Sample {
        register_wh: 0.0,
        power_w,
        current_a: 0.0,
        voltage_v: 0.0,
        soc: 0.0,
    }
}

#[test]
fn given_idle_station_when_read_then_ambient_temperature_and_fan_stopped() {
    let station = station();

    let readings = (
        temperature_c(&station, 0, &drawing(0.0), 0),
        fan_rpm(&station, &drawing(0.0)),
    );

    assert_eq!(readings, (25.0, 0.0));
}

#[test]
fn given_station_at_its_limit_when_read_then_hottest_and_fan_at_full_speed() {
    let station = station();
    let full = drawing(station.limit_w());

    let readings = (
        temperature_c(&station, 0, &full, 0),
        fan_rpm(&station, &full),
    );

    assert_eq!(readings, (45.0, 3000.0));
}
