pub(super) mod certificates;
pub(super) mod client_certificate;
pub(super) mod root_renewal;

use super::ChargingStation;
use crate::api::io::{ConnectFailure, Output};
use crate::protocol::v201::event::EventKind;
use crate::protocol::v201::messages::security::SecurityEventNotificationRequest;
use crate::wire::ci_string::CiString;
use crate::wire::date_time::DateTime;
use serde_json::json;

pub const SECURITY_CTRLR: &str = "SecurityCtrlr";
pub const SECURITY_PROFILE: &str = "SecurityProfile";
pub const ALLOW_CSMS_TLS_WILDCARDS: &str = "AllowCSMSTLSWildcards";
pub const BASIC_AUTH_PASSWORD: &str = "BasicAuthPassword";
pub const CERTIFICATE_ENTRIES: &str = "CertificateEntries";
pub const ORGANIZATION_NAME: &str = "OrganizationName";
pub const CERT_SIGNING_WAIT_MINIMUM: &str = "CertSigningWaitMinimum";
pub const CERT_SIGNING_REPEAT_TIMES: &str = "CertSigningRepeatTimes";
pub const STARTUP_OF_THE_DEVICE: &str = "StartupOfTheDevice";
pub const RESET_OR_REBOOT: &str = "ResetOrReboot";
pub const RECONFIGURATION_OF_SECURITY_PARAMETERS: &str = "ReconfigurationOfSecurityParameters";
pub const FIRMWARE_UPDATED: &str = "FirmwareUpdated";
pub const INVALID_FIRMWARE_SIGNATURE: &str = "InvalidFirmwareSignature";
pub const INVALID_FIRMWARE_SIGNING_CERTIFICATE: &str = "InvalidFirmwareSigningCertificate";
pub const INVALID_CHARGING_STATION_CERTIFICATE: &str = "InvalidChargingStationCertificate";
pub const INVALID_CSMS_CERTIFICATE: &str = "InvalidCsmsCertificate";
const CRITICAL: [&str; 7] = [
    STARTUP_OF_THE_DEVICE,
    RESET_OR_REBOOT,
    FIRMWARE_UPDATED,
    INVALID_FIRMWARE_SIGNATURE,
    INVALID_FIRMWARE_SIGNING_CERTIFICATE,
    INVALID_CHARGING_STATION_CERTIFICATE,
    INVALID_CSMS_CERTIFICATE,
];
const BASIC_AUTH_PROFILES: [u64; 2] = [1, 2];
const TLS_FROM_PROFILE: u64 = 2;
const CLIENT_CERTIFICATE_PROFILE: u64 = 3;

impl ChargingStation {
    pub(super) fn security_event(&mut self, out: &mut Vec<Output>, now: u64, kind: &'static str) {
        let event_type = kind.to_owned();
        self.emit(out, now, EventKind::SecurityEvent { event_type });
        let Ok(name) = CiString::new(kind) else {
            return;
        };
        if CRITICAL.contains(&kind) {
            let request = SecurityEventNotificationRequest {
                kind: name,
                timestamp: DateTime { unix_ms: now },
                tech_info: None,
            };
            self.outbox
                .push("SecurityEventNotification", 0, json!(request));
        }
    }

    pub(super) fn certificate_refused(
        &mut self,
        out: &mut Vec<Output>,
        now: u64,
        failure: ConnectFailure,
    ) {
        if failure != ConnectFailure::CsmsCertificate {
            return;
        }
        self.csms_root_refused();
        if self.certificate_refusal_reported {
            return;
        }
        self.certificate_refusal_reported = true;
        self.security_event(out, now, INVALID_CSMS_CERTIFICATE);
    }

    pub fn basic_auth_password(&self) -> Option<Vec<u8>> {
        let password = self
            .device_model
            .value(SECURITY_CTRLR, BASIC_AUTH_PASSWORD)?;
        let profile = self.connecting_security_profile();
        Some(password.as_bytes().to_vec())
            .filter(|password| !password.is_empty() && BASIC_AUTH_PROFILES.contains(&profile))
    }

    pub(in crate::protocol::v201::charging_station) fn reconnect_due(&mut self, now: u64) -> bool {
        let due = self.reconnect && self.outbox.is_drained(now);
        if due {
            self.reconnect = false;
        }
        due
    }

    pub fn requires_tls(&self) -> bool {
        self.connecting_security_profile() >= TLS_FROM_PROFILE
    }

    pub fn allows_wildcard_certificates(&self) -> bool {
        let allowed = self
            .device_model
            .value(SECURITY_CTRLR, ALLOW_CSMS_TLS_WILDCARDS);
        allowed == Some("true")
    }

    pub fn requires_client_certificate(&self) -> bool {
        self.connecting_security_profile() == CLIENT_CERTIFICATE_PROFILE
    }
}

pub fn survives_disconnect(action: &str) -> bool {
    action == "SecurityEventNotification"
}

#[cfg(test)]
#[path = "mod.test.rs"]
mod tests;
