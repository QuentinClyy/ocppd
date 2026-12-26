use super::meter_values::meter_value;
use crate::protocol::v16::charge_point::ChargePoint;
use crate::protocol::v16::charge_point::provisioning::configuration::{
    CLOCK_ALIGNED_DATA_INTERVAL, METER_VALUES_ALIGNED_DATA, STOP_TXN_ALIGNED_DATA,
};
use crate::protocol::v16::charge_point::transaction::Transaction;
use crate::protocol::v16::messages::datatypes::meter_value::ReadingContext;

impl ChargePoint {
    pub(crate) fn aligned_tick(&mut self, now: u64) {
        let Some(interval) = self.configuration.interval_ms(CLOCK_ALIGNED_DATA_INTERVAL) else {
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
        let aligned = self.configuration.measurands(METER_VALUES_ALIGNED_DATA);
        let stop = self.configuration.measurands(STOP_TXN_ALIGNED_DATA);
        for index in 0..self.transactions.len() {
            let since_wh = self.aligned_wh[index];
            let reading = self.reading(index, now, since_wh, ReadingContext::SampleClock);
            self.aligned_wh[index] = reading.sample.register_wh;
            let Transaction::Active { transaction_id, .. } = self.transactions[index] else {
                self.push_meter_values(index, now, None, &reading, &aligned);
                continue;
            };
            self.push_meter_values(index, now, transaction_id, &reading, &aligned);
            if !stop.is_empty() {
                self.stop_data[index].push(meter_value(now, &reading, &stop));
            }
        }
    }
}

#[cfg(test)]
#[path = "aligned.test.rs"]
mod tests;
