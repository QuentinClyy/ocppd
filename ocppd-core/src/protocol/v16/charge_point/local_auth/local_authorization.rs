use crate::protocol::v16::charge_point::ChargePoint;
use crate::protocol::v16::charge_point::provisioning::configuration::{
    AUTHORIZATION_CACHE_ENABLED, LOCAL_AUTH_LIST_ENABLED, LOCAL_AUTHORIZE_OFFLINE,
    LOCAL_PRE_AUTHORIZE,
};
use crate::protocol::v16::messages::datatypes::id_tag::{AuthorizationStatus, IdTagInfo, IdToken};

impl ChargePoint {
    pub(crate) fn local_list_version(&self) -> i32 {
        if !self.configuration.flag(LOCAL_AUTH_LIST_ENABLED) {
            return -1;
        }
        match self.local_list.len() {
            0 => 0,
            _ => self.local_list.version(),
        }
    }

    pub(crate) fn locally_authorized(&self, id_tag: &IdToken, now: u64) -> Option<IdTagInfo> {
        let when = match self.is_connected() {
            true => LOCAL_PRE_AUTHORIZE,
            false => LOCAL_AUTHORIZE_OFFLINE,
        };
        if !self.configuration.flag(when) {
            return None;
        }
        let listed = self
            .local_list
            .find(id_tag)
            .filter(|_| self.configuration.flag(LOCAL_AUTH_LIST_ENABLED));
        let cached = self
            .cache
            .find(id_tag)
            .filter(|_| self.configuration.flag(AUTHORIZATION_CACHE_ENABLED));
        let info = listed.or(cached)?;
        let valid = info.status == AuthorizationStatus::Accepted
            && info.expiry_date.is_none_or(|expiry| expiry.unix_ms > now);
        valid.then(|| info.clone())
    }

    pub(crate) fn remember(&mut self, id_tag: &IdToken, info: &IdTagInfo) {
        if self.configuration.flag(AUTHORIZATION_CACHE_ENABLED) {
            self.cache.set(id_tag, Some(info));
        }
    }
}

#[cfg(test)]
#[path = "local_authorization.test.rs"]
mod tests;
