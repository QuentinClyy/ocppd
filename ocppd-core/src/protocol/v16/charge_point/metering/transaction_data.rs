use super::meter_values::{Reading, meter_value};
use crate::protocol::v16::charge_point::ChargePoint;
use crate::protocol::v16::charge_point::provisioning::configuration::STOP_TXN_SAMPLED_DATA;
use crate::protocol::v16::messages::datatypes::meter_value::{MeterValue, ReadingContext};

impl ChargePoint {
    pub(crate) fn open_transaction_data(&mut self, now: u64, index: usize) {
        let since_wh = self.station.connectors[index].register_wh;
        let begin = self.stop_sample(now, index, since_wh, ReadingContext::TransactionBegin);
        self.stop_data[index] = begin.into_iter().collect();
    }

    pub(crate) fn sample_transaction_data(&mut self, at: u64, index: usize, reading: &Reading) {
        let measurands = self.configuration.measurands(STOP_TXN_SAMPLED_DATA);
        if !measurands.is_empty() {
            self.stop_data[index].push(meter_value(at, reading, &measurands));
        }
    }

    pub(crate) fn close_transaction_data(
        &mut self,
        now: u64,
        index: usize,
        since_wh: f64,
    ) -> Option<Vec<MeterValue>> {
        let end = self.stop_sample(now, index, since_wh, ReadingContext::TransactionEnd);
        let mut data = std::mem::take(&mut self.stop_data[index]);
        data.extend(end);
        (!data.is_empty()).then_some(data)
    }

    fn stop_sample(
        &self,
        now: u64,
        index: usize,
        since_wh: f64,
        context: ReadingContext,
    ) -> Option<MeterValue> {
        let measurands = self.configuration.measurands(STOP_TXN_SAMPLED_DATA);
        if measurands.is_empty() {
            return None;
        }
        let reading = self.reading(index, now, since_wh, context);
        Some(meter_value(now, &reading, &measurands))
    }
}

#[cfg(test)]
#[path = "transaction_data.test.rs"]
mod tests;
