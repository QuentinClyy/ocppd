use super::Transaction;
use crate::api::event::LinkEvent;
use crate::api::intent::{EvSpec, Intent};
use crate::api::io::Output;
use crate::protocol::v16::charge_point::ChargePoint;
use crate::protocol::v16::event::EventKind;
use crate::protocol::v16::messages::transaction::Reason;
use crate::station::connector::Cable;
use crate::wire::ci_string::CiString;
use serde_json::Value;

impl ChargePoint {
    pub(crate) fn intent(&mut self, out: &mut Vec<Output>, now: u64, intent: Intent) {
        if let Intent::Authorize { connector, id_tag } = &intent {
            return self.authorize(out, now, *connector, id_tag);
        }
        if intent == Intent::PowerCut {
            return self.power_cut(out, now);
        }
        if intent == Intent::Disconnect {
            return self.hold_offline(out, now);
        }
        if intent == Intent::Connect {
            return self.release(out, now);
        }
        if let Intent::SetCsms { url } = &intent {
            return self.change_csms(out, now, url);
        }
        if intent == Intent::Shutdown {
            return self.shut_down(out, now);
        }
        if let Intent::FailTransfer { stage } = intent {
            return self.failing.add(stage);
        }
        if let Intent::Configure { key, value } = &intent {
            return self.configure_locally(out, now, key, value);
        }
        if let Intent::Send { action, .. } = &intent
            && action.trim().is_empty()
        {
            return self.reject(out, now, None, "send needs an action");
        }
        if let Intent::Send { action, payload } = intent {
            return self
                .outbox
                .push_from_client(&action, Value::Object(payload));
        }
        if let Intent::SetDataTransferVendors { vendors } = intent {
            self.station.data_transfer_vendors = vendors.clone();
            let kind = LinkEvent::DataTransferVendorsChanged { vendors };
            return self.emit(out, now, EventKind::Link(kind));
        }
        if let Intent::BackupPower { backup } = intent {
            return self.backup_power = backup;
        }
        match intent {
            Intent::Fault { connector: 0 } => return self.station_faulted = true,
            Intent::ClearFault { connector: 0 } => return self.station_faulted = false,
            _ => {}
        }
        let connector = intent.connector();
        let Some(index) = connector.and_then(|connector| self.index_of(connector)) else {
            return self.reject(out, now, connector, "unknown connector");
        };
        match intent {
            Intent::PlugIn { ev, .. } => self.plug_in(out, now, index, ev),
            Intent::Stop { .. } => self.stop_by_driver(out, now, index),
            Intent::Unplug { .. } => self.unplug(out, now, index),
            Intent::UnplugEv { .. } => self.unplug_ev(out, now, index),
            Intent::Fault { .. } => self.fault(out, now, index),
            Intent::ClearFault { .. } => self.station.connectors[index].repair(),
            Intent::LockFailure { .. } => self.station.connectors[index].lock_broken = true,
            Intent::SuspendEv { .. } | Intent::ResumeEv { .. } => {
                let suspended = matches!(intent, Intent::SuspendEv { .. });
                if !self.station.connectors[index].suspend_ev(now, suspended) {
                    self.reject(out, now, Some(index as u32 + 1), "nothing plugged in");
                }
            }
            Intent::Authorize { .. }
            | Intent::PowerCut
            | Intent::Disconnect
            | Intent::Connect
            | Intent::SetCsms { .. }
            | Intent::Shutdown
            | Intent::FailTransfer { .. }
            | Intent::Configure { .. }
            | Intent::BackupPower { .. }
            | Intent::Send { .. }
            | Intent::SetDataTransferVendors { .. } => {}
        }
    }

    fn plug_in(&mut self, out: &mut Vec<Output>, now: u64, index: usize, ev: EvSpec) {
        let connector = &mut self.station.connectors[index];
        if connector.plugged.is_some() {
            return self.reject(out, now, Some(index as u32 + 1), "already plugged in");
        }
        match ev.ev() {
            Ok(described) => connector.plug_in(described, ev.soc),
            Err(reason) => return self.reject(out, now, Some(index as u32 + 1), reason),
        }
        let resumes = matches!(self.transactions[index], Transaction::Active { .. });
        if resumes && !self.faulted(index) {
            self.supply_power(now, index);
        }
        self.start_held(out, now);
    }

    fn authorize(&mut self, out: &mut Vec<Output>, now: u64, connector: Option<u32>, id_tag: &str) {
        let id_tag = match CiString::new(id_tag) {
            Ok(id_tag) => id_tag,
            Err(err) => return self.reject(out, now, connector, &err.to_string()),
        };
        if self.resetting.is_some() {
            return self.reject(out, now, connector, "resetting");
        }
        if !self.is_accepted() && self.locally_authorized(&id_tag, now).is_none() {
            let reason = match self.is_connected() {
                true => "not registered",
                false => "offline",
            };
            return self.reject(out, now, connector, reason);
        }
        let index = match connector {
            Some(connector) => match self.index_of(connector) {
                Some(index) => index,
                None => return self.reject(out, now, Some(connector), "unknown connector"),
            },
            None => {
                let waiting: Vec<usize> = (0..self.transactions.len())
                    .filter(|&index| {
                        self.station.connectors[index].plugged.is_some()
                            && self.transactions[index] == Transaction::Idle
                            && !self.unavailable(index)
                    })
                    .collect();
                match waiting[..] {
                    [index] => index,
                    [] if self.held.is_some() => {
                        return self.reject(out, now, None, "authorization pending");
                    }
                    [] => return self.hold_for_authorization(out, now, id_tag, None, None),
                    _ => return self.reject(out, now, None, "ambiguous connector"),
                }
            }
        };
        let connector = Some(index as u32 + 1);
        let started_with = |transaction: &Transaction| matches!(transaction, Transaction::Active { id_tag: started, .. } if *started == id_tag);
        if started_with(&self.transactions[index]) {
            return self.stop(out, now, index, Reason::Local);
        }
        if let Transaction::Active {
            parent_id_tag: Some(_),
            ..
        } = self.transactions[index]
        {
            return self.authorize_to_stop(out, now, index, id_tag);
        }
        if self.transactions[index] != Transaction::Idle {
            return self.reject(out, now, connector, "transaction in progress");
        }
        if self.unavailable(index) {
            return self.reject(out, now, connector, "unavailable");
        }
        let plugged = self.station.connectors[index].plugged.is_some();
        if self.held_for(index) || (!plugged && self.held.is_some()) {
            return self.reject(out, now, connector, "authorization pending");
        }
        if !plugged {
            return self.hold_for_authorization(out, now, id_tag, Some(index), None);
        }
        self.authorize_on(out, now, index, id_tag, None);
    }

    fn stop_by_driver(&mut self, out: &mut Vec<Output>, now: u64, index: usize) {
        if !matches!(self.transactions[index], Transaction::Active { .. }) {
            return self.reject(out, now, Some(index as u32 + 1), "no active transaction");
        }
        self.stop(out, now, index, Reason::Local);
    }

    fn unplug(&mut self, out: &mut Vec<Output>, now: u64, index: usize) {
        if !self.station.connectors[index].occupied() {
            return self.reject(out, now, Some(index as u32 + 1), "nothing plugged in");
        }
        if !self.stops_on_ev_disconnect() {
            let locked = matches!(
                self.transactions[index],
                Transaction::Starting { .. } | Transaction::Active { .. }
            );
            if locked && self.station.connectors[index].cable == Cable::Socket {
                return self.reject(out, now, Some(index as u32 + 1), "cable locked");
            }
            if matches!(self.transactions[index], Transaction::Active { .. }) {
                return self.disconnect_car(now, index);
            }
        }
        self.stop(out, now, index, Reason::EvDisconnected);
        self.station.connectors[index].unplug(now);
        if self.transactions[index] == Transaction::Finished {
            self.transactions[index] = Transaction::Idle;
        }
    }

    fn unplug_ev(&mut self, out: &mut Vec<Output>, now: u64, index: usize) {
        if self.station.connectors[index].plugged.is_none() {
            return self.reject(out, now, Some(index as u32 + 1), "nothing plugged in");
        }
        if !self.stops_on_ev_disconnect()
            && matches!(self.transactions[index], Transaction::Active { .. })
        {
            return self.disconnect_car(now, index);
        }
        self.stop(out, now, index, Reason::EvDisconnected);
        self.station.connectors[index].unplug_ev(now);
        let freed = !self.station.connectors[index].occupied();
        if freed && self.transactions[index] == Transaction::Finished {
            self.transactions[index] = Transaction::Idle;
        }
    }

    fn disconnect_car(&mut self, now: u64, index: usize) {
        self.station.connectors[index].unplug_ev(now);
        self.reported[index + 1] = None;
    }
}

#[cfg(test)]
#[path = "driver.test.rs"]
mod tests;
