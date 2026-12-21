use super::*;

fn env<'a>(pairs: &'a [(&'a str, &'a str)]) -> impl Fn(&str) -> Option<String> + 'a {
    move |key| {
        pairs
            .iter()
            .find(|(k, _)| *k == key)
            .map(|(_, v)| v.to_string())
    }
}

#[test]
fn given_xdg_config_home_then_the_file_is_under_it_else_under_home() {
    assert_eq!(
        path(env(&[("XDG_CONFIG_HOME", "/c"), ("HOME", "/h")])),
        PathBuf::from("/c/ocppd/csms.json")
    );
    assert_eq!(
        path(env(&[("XDG_CONFIG_HOME", ""), ("HOME", "/h")])),
        PathBuf::from("/h/.config/ocppd/csms.json")
    );
}

#[test]
fn given_a_saved_address_when_loaded_then_the_same_comes_back() {
    let dir = std::env::temp_dir().join(format!("ocppd-saved-{}", std::process::id()));
    let file = dir.join("ocppd/csms.json");
    let csms = Csms::pair("ws://a/{ocpp}", "wss://b/{ocpp}").unwrap();

    save(&file, &csms).unwrap();
    let loaded = load(&file);

    fs::remove_dir_all(&dir).unwrap();
    assert_eq!(loaded, Some(csms));
}

#[test]
fn given_no_file_or_a_bad_one_when_loaded_then_nothing() {
    let dir = std::env::temp_dir().join(format!("ocppd-bad-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let file = dir.join("csms.json");
    fs::write(&file, r#"{"ws":"http://a"}"#).unwrap();

    let bad = load(&file);
    let missing = load(&dir.join("none.json"));

    fs::remove_dir_all(&dir).unwrap();
    assert_eq!((bad, missing), (None, None));
}
