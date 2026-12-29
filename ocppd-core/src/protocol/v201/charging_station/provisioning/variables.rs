use crate::api::io::Output;
use crate::api::setting::Setting;
use crate::protocol::v201::charging_station::ChargingStation;
use crate::protocol::v201::charging_station::device_model::shortcut;
use crate::protocol::v201::charging_station::device_model::table::{
    AVAILABILITY_STATE, CLOCK_CTRLR, DATE_TIME, OCPP_COMM_CTRLR, POWER,
};
use crate::protocol::v201::charging_station::display::{DISPLAY_MESSAGE_CTRLR, DISPLAY_MESSAGES};
use crate::protocol::v201::charging_station::local_auth::{
    AUTH_CACHE_CTRLR, ENTRIES, LOCAL_AUTH_LIST_CTRLR,
};
use crate::protocol::v201::charging_station::provisioning::network_profile::{
    ACTIVE_NETWORK_PROFILE, NETWORK_CONFIGURATION_PRIORITY,
};
use crate::protocol::v201::charging_station::security::{
    BASIC_AUTH_PASSWORD, CERTIFICATE_ENTRIES, RECONFIGURATION_OF_SECURITY_PARAMETERS,
    SECURITY_CTRLR, SECURITY_PROFILE,
};
use crate::protocol::v201::charging_station::smart_charging::SMART_CHARGING_CTRLR;
use crate::protocol::v201::event::EventKind;
use crate::protocol::v201::messages::availability::ConnectorStatus;
use crate::protocol::v201::messages::datatypes::component::{
    AttributeType, Component, Evse, Variable,
};
use crate::protocol::v201::messages::provisioning::report::Mutability;
use crate::protocol::v201::messages::provisioning::variables::{
    GetVariableResult, GetVariableStatus, GetVariablesRequest, GetVariablesResponse,
    SetVariableData, SetVariableResult, SetVariableStatus, SetVariablesRequest,
    SetVariablesResponse,
};
use crate::wire::ci_string::CiString;
use crate::wire::date_time::DateTime;

const DERIVED: [(&str, &str); 9] = [
    (CLOCK_CTRLR, DATE_TIME),
    (SECURITY_CTRLR, CERTIFICATE_ENTRIES),
    (AUTH_CACHE_CTRLR, ENTRIES),
    (LOCAL_AUTH_LIST_CTRLR, ENTRIES),
    (SMART_CHARGING_CTRLR, ENTRIES),
    (DISPLAY_MESSAGE_CTRLR, DISPLAY_MESSAGES),
    ("ChargingStation", AVAILABILITY_STATE),
    ("ChargingStation", "SupplyPhases"),
    (OCPP_COMM_CTRLR, ACTIVE_NETWORK_PROFILE),
];

impl ChargingStation {
    pub fn set_basic_auth_password(&mut self, password: &str) -> bool {
        self.configure("SecurityCtrlr.BasicAuthPassword", password)
    }

    pub fn configure(&mut self, key: &str, value: &str) -> bool {
        let Some((component, variable)) = shortcut::parse(key) else {
            return false;
        };
        !is_derived(&component, &variable)
            && self.device_model.provision(&component, &variable, value)
    }

    pub fn settings(&mut self, now: u64) -> Vec<Setting> {
        self.refresh_device_model(now);
        self.device_model
            .entries()
            .iter()
            .filter(|entry| entry.component.evse.is_none())
            .map(|entry| Setting {
                key: shortcut::name(&entry.component, &entry.variable),
                readonly: entry.mutability == Mutability::ReadOnly,
                value: (entry.mutability != Mutability::WriteOnly).then(|| entry.value.clone()),
            })
            .collect()
    }

    pub(in crate::protocol::v201::charging_station) fn configure_locally(
        &mut self,
        out: &mut Vec<Output>,
        now: u64,
        key: &str,
        value: &str,
    ) {
        let Some((component, variable)) = shortcut::parse(key) else {
            return self.reject(
                out,
                now,
                None,
                &format!("{key} refused: not Component.Variable"),
            );
        };
        if self.device_model.is_read_only(&component, &variable) {
            return self.configure_read_only(out, now, key, value);
        }
        let Ok(attribute_value) = CiString::new(value) else {
            return self.reject(out, now, None, &format!("{key} refused: too long"));
        };
        let request = SetVariablesRequest {
            set_variable_data: vec![SetVariableData {
                attribute_type: None,
                attribute_value,
                component,
                variable,
            }],
        };
        let response = self.set_variables(out, now, request);
        let status = response.set_variable_result[0].attribute_status;
        if !matches!(
            status,
            SetVariableStatus::Accepted | SetVariableStatus::RebootRequired
        ) {
            self.reject(out, now, None, &format!("{key} refused ({status:?})"));
        }
    }

    fn configure_read_only(&mut self, out: &mut Vec<Output>, now: u64, key: &str, value: &str) {
        let Some((component, variable)) = shortcut::parse(key) else {
            return;
        };
        if self.is_connected() {
            return self.reject(
                out,
                now,
                None,
                &format!("{key} refused: read-only while connected"),
            );
        }
        if is_derived(&component, &variable) {
            return self.reject(
                out,
                now,
                None,
                &format!("{key} refused: derived from the station"),
            );
        }
        if !self.device_model.provision(&component, &variable, value) {
            return self.reject(out, now, None, &format!("{key} refused: not a valid value"));
        }
        let security_profile =
            component.name.as_str() == SECURITY_CTRLR && variable.name.as_str() == SECURITY_PROFILE;
        if security_profile {
            self.sync_first_profile();
        }
        let kind = EventKind::VariableChanged {
            component: component.name.as_str().to_owned(),
            variable: variable.name.as_str().to_owned(),
            value: value.to_owned(),
        };
        self.emit(out, now, kind);
    }

    pub(in crate::protocol::v201::charging_station) fn get_variables(
        &mut self,
        now: u64,
        request: GetVariablesRequest,
    ) -> GetVariablesResponse {
        self.refresh_device_model(now);
        let results = request.get_variable_data.into_iter().map(|data| {
            let attribute_type = data.attribute_type.unwrap_or_default();
            let (attribute_status, value) = match attribute_type {
                AttributeType::Actual => self.device_model.get(&data.component, &data.variable),
                _ => (GetVariableStatus::NotSupportedAttributeType, None),
            };
            GetVariableResult {
                attribute_status_info: None,
                attribute_status,
                attribute_type,
                attribute_value: value.and_then(|value| CiString::new(&value).ok()),
                component: data.component,
                variable: data.variable,
            }
        });
        GetVariablesResponse {
            get_variable_result: results.collect(),
        }
    }

    pub(in crate::protocol::v201::charging_station) fn set_variables(
        &mut self,
        out: &mut Vec<Output>,
        now: u64,
        request: SetVariablesRequest,
    ) -> SetVariablesResponse {
        let mut results = Vec::new();
        for data in request.set_variable_data {
            let attribute_type = data.attribute_type.unwrap_or_default();
            let value = data.attribute_value.as_str();
            let priority = data.component.name.as_str() == OCPP_COMM_CTRLR
                && data.variable.name.as_str() == NETWORK_CONFIGURATION_PRIORITY;
            let attribute_status = match attribute_type {
                AttributeType::Actual if priority && !self.priority_allowed(value) => {
                    SetVariableStatus::Rejected
                }
                AttributeType::Actual => {
                    self.device_model
                        .set(&data.component, &data.variable, value)
                }
                _ => SetVariableStatus::NotSupportedAttributeType,
            };
            let attribute_status = match attribute_status {
                SetVariableStatus::Accepted if priority => SetVariableStatus::RebootRequired,
                other => other,
            };
            let changed = matches!(
                attribute_status,
                SetVariableStatus::Accepted | SetVariableStatus::RebootRequired
            );
            let secret = data.variable.name.as_str() == BASIC_AUTH_PASSWORD;
            if changed && secret {
                self.security_event(out, now, RECONFIGURATION_OF_SECURITY_PARAMETERS);
                self.reconnect = true;
            } else if changed {
                let kind = EventKind::VariableChanged {
                    component: data.component.name.as_str().to_owned(),
                    variable: data.variable.name.as_str().to_owned(),
                    value: value.to_owned(),
                };
                self.emit(out, now, kind);
            }
            results.push(SetVariableResult {
                attribute_type,
                attribute_status,
                attribute_status_info: None,
                component: data.component,
                variable: data.variable,
            });
        }
        SetVariablesResponse {
            set_variable_result: results,
        }
    }

    pub(in crate::protocol::v201::charging_station) fn refresh_device_model(&mut self, now: u64) {
        let date_time = DateTime { unix_ms: now }.to_string();
        self.device_model
            .set_value(CLOCK_CTRLR, None, DATE_TIME, date_time);
        self.refresh_state(now);
    }

    pub(in crate::protocol::v201::charging_station) fn refresh_state(&mut self, now: u64) {
        let certificates = self.certificate_count().to_string();
        self.device_model
            .set_value(SECURITY_CTRLR, None, CERTIFICATE_ENTRIES, certificates);
        let entries = self.local_list.tokens.len().to_string();
        self.device_model
            .set_value(LOCAL_AUTH_LIST_CTRLR, None, ENTRIES, entries);
        let entries = self.cache.tokens.len().to_string();
        self.device_model
            .set_value(AUTH_CACHE_CTRLR, None, ENTRIES, entries);
        let station = match self.station_availability.operative {
            true => "Available",
            false => "Unavailable",
        };
        self.device_model.set_value(
            "ChargingStation",
            None,
            AVAILABILITY_STATE,
            station.to_owned(),
        );
        for index in 0..self.station.connectors.len() {
            let state = format!("{:?}", self.connector_status(index));
            let id = index as u32 + 1;
            for (component, connector_id) in [("EVSE", None), ("Connector", Some(1))] {
                let evse = Some(Evse { id, connector_id });
                self.device_model
                    .set_value(component, evse, AVAILABILITY_STATE, state.clone());
            }
            let power = self.station.connectors[index].sample(now).power_w;
            let evse = Some(Evse {
                id,
                connector_id: None,
            });
            self.device_model
                .set_value("EVSE", evse, POWER, format!("{power:.0}"));
        }
    }

    pub(in crate::protocol::v201::charging_station) fn connector_status(
        &self,
        index: usize,
    ) -> ConnectorStatus {
        if self.station.connectors[index].fault.is_some() {
            return ConnectorStatus::Faulted;
        }
        if !self.operative(index) {
            return ConnectorStatus::Unavailable;
        }
        match self.station.connectors[index].occupied() {
            true => ConnectorStatus::Occupied,
            false if self.reserved(index) => ConnectorStatus::Reserved,
            false => ConnectorStatus::Available,
        }
    }
}

fn is_derived(component: &Component, variable: &Variable) -> bool {
    DERIVED.iter().any(|(derived_component, derived_variable)| {
        component
            .name
            .as_str()
            .eq_ignore_ascii_case(derived_component)
            && variable
                .name
                .as_str()
                .eq_ignore_ascii_case(derived_variable)
    })
}

#[cfg(test)]
#[path = "variables.test.rs"]
mod tests;
