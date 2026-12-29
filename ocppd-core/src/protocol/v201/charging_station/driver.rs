use super::ChargingStation;
use super::device_model::table::{STOP_TX_ON_EV_SIDE_DISCONNECT, TX_CTRLR};
use super::transaction::Authorization;
use crate::api::event::LinkEvent;
use crate::api::intent::Intent;
use crate::api::io::Output;
use crate::protocol::v201::event::EventKind;
use crate::protocol::v201::messages::transaction::TriggerReason;
use crate::station::connector::Fault;
use serde_json::Value;

impl ChargingStation {
    pub(super) fn intent(&mut self, out: &mut Vec<Output>, now: u64, intent: Intent) {
        if let Intent::Authorize { connector, id_tag } = &intent {
            return self.present_id_token(out, now, *connector, id_tag);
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
        if let Intent::BackupPower { .. } = intent {
            return self.reject(out, now, None, "backup power is for 1.6 stations");
        }
        let evse = intent.connector();
        let index = evse
            .and_then(|evse| evse.checked_sub(1))
            .map(|index| index as usize)
            .filter(|&index| index < self.station.connectors.len());
        let Some(index) = index else {
            return self.reject(out, now, evse, "unknown connector");
        };
        let plugged = self.station.connectors[index].plugged.is_some();
        match intent {
            Intent::PlugIn { .. } if plugged => self.reject(out, now, evse, "already plugged in"),
            Intent::PlugIn { ev, .. } => {
                let described = match ev.ev() {
                    Ok(described) => described,
                    Err(reason) => return self.reject(out, now, evse, reason),
                };
                self.station.connectors[index].plug_in(described, ev.soc);
                if self.station.connectors[index].fault == Some(Fault::ConnectorLock) {
                    self.lock_failed(now, index);
                }
                self.settle(out, now, index, TriggerReason::CablePluggedIn);
            }
            Intent::Unplug { .. } if !self.station.connectors[index].occupied() => {
                self.reject(out, now, evse, "nothing plugged in")
            }
            Intent::UnplugEv { .. } if !plugged => {
                self.reject(out, now, evse, "nothing plugged in")
            }
            Intent::Unplug { .. } | Intent::UnplugEv { .. } => {
                match intent {
                    Intent::UnplugEv { .. } => self.station.connectors[index].unplug_ev(now),
                    _ => self.station.connectors[index].unplug(now),
                }
                if self
                    .device_model
                    .value(TX_CTRLR, STOP_TX_ON_EV_SIDE_DISCONNECT)
                    == Some("true")
                {
                    self.sessions[index].authorization = Authorization::None;
                }
                if let Authorization::Authorized { at, .. } =
                    &mut self.sessions[index].authorization
                {
                    *at = now;
                }
                self.settle(out, now, index, TriggerReason::EvCommunicationLost);
            }
            Intent::Stop { .. } => {
                let session = &self.sessions[index];
                if session.transaction.is_none() && session.authorization == Authorization::None {
                    return self.reject(out, now, evse, "no active transaction");
                }
                self.sessions[index].authorization = Authorization::None;
                self.settle(out, now, index, TriggerReason::StopAuthorized);
            }
            Intent::Fault { .. } => self.fault(out, now, index),
            Intent::ClearFault { .. } => {
                self.station.connectors[index].repair();
                self.lock_repaired(index);
            }
            Intent::LockFailure { .. } => self.station.connectors[index].lock_broken = true,
            Intent::SuspendEv { .. } | Intent::ResumeEv { .. } => {
                let suspended = matches!(intent, Intent::SuspendEv { .. });
                if !self.station.connectors[index].suspend_ev(now, suspended) {
                    return self.reject(out, now, evse, "nothing plugged in");
                }
                self.settle(out, now, index, TriggerReason::ChargingStateChanged);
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
}
