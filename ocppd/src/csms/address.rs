use serde::{Deserialize, Deserializer, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct Csms {
    pub ws: String,
    pub wss: String,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum Given {
    One(String),
    Pair {
        #[serde(default)]
        ws: String,
        #[serde(default)]
        wss: String,
    },
}

impl<'de> Deserialize<'de> for Csms {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Csms, D::Error> {
        let csms = match Given::deserialize(deserializer)? {
            Given::One(url) => Csms::default().with(&url),
            Given::Pair { ws, wss } => Csms::pair(&ws, &wss),
        };
        csms.map_err(serde::de::Error::custom)
    }
}

impl Csms {
    pub fn with(mut self, url: &str) -> Result<Csms, String> {
        let url = url.trim().trim_end_matches('/');
        if url.starts_with("wss://") {
            self.wss = url.to_owned();
        } else if url.starts_with("ws://") {
            self.ws = url.to_owned();
        } else {
            return Err(format!("{url} is not a ws:// or wss:// url"));
        }
        Ok(self)
    }

    pub fn pair(ws: &str, wss: &str) -> Result<Csms, String> {
        let (ws, wss) = (ws.trim(), wss.trim());
        if !ws.is_empty() && !ws.starts_with("ws://") {
            return Err("ws must start with ws://".into());
        }
        if !wss.is_empty() && !wss.starts_with("wss://") {
            return Err("wss must start with wss://".into());
        }
        if ws.is_empty() && wss.is_empty() {
            return Err("needs a ws:// or a wss:// url".into());
        }
        Ok(Csms {
            ws: ws.trim_end_matches('/').to_owned(),
            wss: wss.trim_end_matches('/').to_owned(),
        })
    }

    pub fn is_empty(&self) -> bool {
        self.ws.is_empty() && self.wss.is_empty()
    }

    pub fn url(&self) -> &str {
        match self.ws.is_empty() {
            true => &self.wss,
            false => &self.ws,
        }
    }

    pub fn secure(&self) -> String {
        match self.wss.is_empty() {
            true => self.ws.replacen("ws://", "wss://", 1),
            false => self.wss.clone(),
        }
    }

    pub fn connects_to(&self, held: &str, needs_tls: bool) -> String {
        match needs_tls && held == self.url() {
            true => self.secure(),
            false => held.to_owned(),
        }
    }
}

#[cfg(test)]
#[path = "address.test.rs"]
mod tests;
