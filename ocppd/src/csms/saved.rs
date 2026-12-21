use crate::csms::address::Csms;
use std::fs;
use std::path::{Path, PathBuf};

pub fn path(env: impl Fn(&str) -> Option<String>) -> PathBuf {
    let set = |key: &str| env(key).filter(|value| !value.is_empty());
    let config = match set("XDG_CONFIG_HOME") {
        Some(config) => PathBuf::from(config),
        None => Path::new(&set("HOME").unwrap_or_default()).join(".config"),
    };
    config.join("ocppd/csms.json")
}

pub fn load(path: &Path) -> Option<Csms> {
    let text = fs::read_to_string(path).ok()?;
    match serde_json::from_str(&text) {
        Ok(csms) => Some(csms),
        Err(err) => {
            eprintln!("ocppd: ignoring {}: {err}", path.display());
            None
        }
    }
}

pub fn save(path: &Path, csms: &Csms) -> Result<(), String> {
    let unwritable = |err: std::io::Error| format!("cannot write {}: {err}", path.display());
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir).map_err(unwritable)?;
    }
    let json = serde_json::to_string(csms).map_err(|err| err.to_string())?;
    fs::write(path, json + "\n").map_err(unwritable)
}

#[cfg(test)]
#[path = "saved.test.rs"]
mod tests;
