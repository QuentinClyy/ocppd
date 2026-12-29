pub mod body;
pub mod charge;
pub mod connector;
pub mod electrical;
pub mod jitter;

use charge::{Current, Supply};
use connector::Connector;

pub struct Station {
    pub id: String,
    pub vendor: String,
    pub model: String,
    pub serial_number: String,
    pub firmware_version: String,
    pub voltage_v: f64,
    pub max_current_a: f64,
    pub phases: u32,
    pub max_output_a: f64,
    pub jitter: bool,
    pub main_meter: bool,
    pub data_transfer_vendors: Vec<String>,
    pub connectors: Vec<Connector>,
}

impl Station {
    pub fn accepts_data_transfer_from(&self, vendor_id: &str) -> bool {
        self.data_transfer_vendors
            .iter()
            .any(|vendor| vendor.eq_ignore_ascii_case(vendor_id))
    }

    pub fn limit_w(&self) -> f64 {
        self.voltage_v * self.max_current_a * f64::from(self.phases)
    }

    pub fn current(&self) -> Current {
        self.connectors
            .first()
            .map_or(Current::Ac, |connector| connector.current)
    }

    pub fn supply(&self, index: usize) -> Supply {
        Supply {
            current: self.connectors[index].current,
            phases: self.phases,
            max_output_a: self.max_output_a,
        }
    }
}
