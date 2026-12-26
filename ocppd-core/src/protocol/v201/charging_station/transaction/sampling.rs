use super::Mark;
use crate::api::io::Output;
use crate::protocol::v201::charging_station::ChargingStation;
use crate::protocol::v201::charging_station::metering::{
    ALIGNED_DATA_CTRLR, MEASURANDS_VARIABLE, SAMPLED_DATA_CTRLR, TX_ENDED_MEASURANDS,
};
use crate::protocol::v201::event::EventKind;
use crate::protocol::v201::messages::datatypes::meter_value::{MeterValue, ReadingContext};
use crate::protocol::v201::messages::transaction::{TransactionEventType, TriggerReason};
use crate::station::electrical;

const TX_STARTED_MEASURANDS: &str = "TxStartedMeasurands";
const TX_UPDATED_MEASURANDS: &str = "TxUpdatedMeasurands";
const TX_UPDATED_INTERVAL: &str = "TxUpdatedInterval";
const TX_ENDED_INTERVAL: &str = "TxEndedInterval";

impl ChargingStation {
    pub(super) fn started_sample(&self, now: u64, index: usize) -> Vec<MeterValue> {
        let measurands = (SAMPLED_DATA_CTRLR, TX_STARTED_MEASURANDS);
        let context = ReadingContext::TransactionBegin;
        self.meter_value(now, index, measurands, context)
            .into_iter()
            .collect()
    }

    pub(super) fn ended_sample(&self, now: u64, index: usize, last: bool) -> Vec<MeterValue> {
        let measurands = (SAMPLED_DATA_CTRLR, TX_ENDED_MEASURANDS);
        let context = match last {
            true => ReadingContext::TransactionEnd,
            false => ReadingContext::TransactionBegin,
        };
        self.meter_value(now, index, measurands, context)
            .into_iter()
            .collect()
    }

    pub(super) fn ended_samples(&mut self, now: u64, index: usize) -> Vec<MeterValue> {
        let end = self.ended_sample(now, index, true);
        let Some(transaction) = &mut self.sessions[index].transaction else {
            return end;
        };
        let mut samples = std::mem::take(&mut transaction.ended_samples);
        samples.extend(end);
        samples
    }

    pub(super) fn sample_transaction(&mut self, out: &mut Vec<Output>, now: u64, index: usize) {
        let updated = self.interval_ms(SAMPLED_DATA_CTRLR, TX_UPDATED_INTERVAL);
        let ended = self.interval_ms(SAMPLED_DATA_CTRLR, TX_ENDED_INTERVAL);
        let clock = self.interval_ms(ALIGNED_DATA_CTRLR, TX_ENDED_INTERVAL);
        let Some(transaction) = &self.sessions[index].transaction else {
            return;
        };
        let clock_due =
            clock.is_some_and(|interval| now / interval > transaction.clock_sample.at / interval);
        let periodic_due =
            updated.is_some_and(|interval| now >= transaction.periodic.at + interval);
        let sample_due =
            ended.is_some_and(|interval| now >= transaction.ended_sample.at + interval);
        let mark = Mark {
            at: now,
            wh: self.station.connectors[index].sample(now).register_wh,
        };
        if periodic_due {
            let measurands = (SAMPLED_DATA_CTRLR, TX_UPDATED_MEASURANDS);
            let periodic = self.meter_value(now, index, measurands, ReadingContext::SamplePeriodic);
            if let Some(transaction) = &mut self.sessions[index].transaction {
                transaction.periodic = mark;
            }
            let updated = TransactionEventType::Updated;
            let trigger = TriggerReason::MeterValuePeriodic;
            self.send_transaction_event(
                out,
                now,
                index,
                updated,
                trigger,
                periodic.into_iter().collect(),
            );
            let sample = self.station.connectors[index].sample(now);
            let lines = electrical::lines(&self.station, index, &sample, now);
            let kind = EventKind::MeterSample {
                evse: index as u32 + 1,
                meter: electrical::meter(&sample, &lines),
            };
            self.emit(out, now, kind);
        }
        if sample_due {
            let measurands = (SAMPLED_DATA_CTRLR, TX_ENDED_MEASURANDS);
            let sample = self.meter_value(now, index, measurands, ReadingContext::SamplePeriodic);
            if let Some(transaction) = &mut self.sessions[index].transaction {
                transaction.ended_sample = mark;
                transaction.ended_samples.extend(sample);
            }
        }
        if clock_due {
            let measurands = (ALIGNED_DATA_CTRLR, TX_ENDED_MEASURANDS);
            let sample = self.meter_value(now, index, measurands, ReadingContext::SampleClock);
            if let Some(transaction) = &mut self.sessions[index].transaction {
                transaction.clock_sample = mark;
                transaction.ended_samples.extend(sample);
            }
        }
    }

    pub(in crate::protocol::v201::charging_station) fn interval_from(
        &self,
        index: usize,
        measurands: (&str, &str),
    ) -> Option<f64> {
        let transaction = self.sessions[index].transaction.as_ref();
        let mark = match measurands {
            (SAMPLED_DATA_CTRLR, TX_UPDATED_MEASURANDS) => transaction.map(|tx| tx.periodic),
            (SAMPLED_DATA_CTRLR, TX_ENDED_MEASURANDS) => transaction.map(|tx| tx.ended_sample),
            (ALIGNED_DATA_CTRLR, TX_ENDED_MEASURANDS) => transaction.map(|tx| tx.clock_sample),
            (ALIGNED_DATA_CTRLR, MEASURANDS_VARIABLE) => return Some(self.aligned_wh[index]),
            _ => None,
        };
        mark.map(|mark| mark.wh)
    }

    pub(in crate::protocol::v201::charging_station) fn sampling_deadline(&self) -> Option<u64> {
        let updated = self.interval_ms(SAMPLED_DATA_CTRLR, TX_UPDATED_INTERVAL);
        let ended = self.interval_ms(SAMPLED_DATA_CTRLR, TX_ENDED_INTERVAL);
        let clock = self.interval_ms(ALIGNED_DATA_CTRLR, TX_ENDED_INTERVAL);
        self.sessions
            .iter()
            .filter_map(|session| session.transaction.as_ref())
            .flat_map(|transaction| {
                let periodic = updated.map(|interval| transaction.periodic.at + interval);
                let sample = ended.map(|interval| transaction.ended_sample.at + interval);
                let boundary =
                    clock.map(|interval| (transaction.clock_sample.at / interval + 1) * interval);
                periodic.into_iter().chain(sample).chain(boundary)
            })
            .min()
    }
}

#[cfg(test)]
#[path = "sampling.test.rs"]
mod tests;
