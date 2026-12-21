use super::*;

fn parsed(json: &str) -> Result<Csms, String> {
    serde_json::from_str(json).map_err(|err| err.to_string())
}

fn csms(ws: &str, wss: &str) -> Csms {
    Csms {
        ws: ws.into(),
        wss: wss.into(),
    }
}

#[test]
fn given_one_url_when_parsed_then_its_scheme_picks_the_slot() {
    assert_eq!(parsed(r#""ws://a/ocpp/""#), Ok(csms("ws://a/ocpp", "")));
    assert_eq!(parsed(r#""wss://a""#), Ok(csms("", "wss://a")));
}

#[test]
fn given_a_pair_when_parsed_then_both_are_kept() {
    let found = parsed(r#"{"ws":"ws://a","wss":"wss://b/"}"#);

    assert_eq!(found, Ok(csms("ws://a", "wss://b")));
}

#[test]
fn given_a_wrong_scheme_or_nothing_when_parsed_then_refused_with_the_reason() {
    let cases = [
        (r#""http://a""#, "http://a is not a ws:// or wss:// url"),
        (r#"{"ws":"wss://a"}"#, "ws must start with ws://"),
        (r#"{"wss":"ws://a"}"#, "wss must start with wss://"),
        (r#"{}"#, "needs a ws:// or a wss:// url"),
    ];

    for (json, reason) in cases {
        let found = parsed(json);

        assert!(
            found.as_ref().is_err_and(|err| err.contains(reason)),
            "{json}: {found:?}"
        );
    }
}

#[test]
fn given_only_ws_when_tls_is_needed_then_the_same_address_over_wss() {
    let given = csms("ws://a:8180/ocpp", "");

    assert_eq!(
        given.connects_to("ws://a:8180/ocpp", false),
        "ws://a:8180/ocpp"
    );
    assert_eq!(
        given.connects_to("ws://a:8180/ocpp", true),
        "wss://a:8180/ocpp"
    );
}

#[test]
fn given_both_when_tls_is_needed_or_not_then_the_matching_one() {
    let given = csms("ws://a", "wss://b");

    assert_eq!(given.connects_to("ws://a", false), "ws://a");
    assert_eq!(given.connects_to("ws://a", true), "wss://b");
}

#[test]
fn given_only_wss_then_every_profile_uses_it() {
    let given = csms("", "wss://b");

    assert_eq!(given.connects_to("wss://b", false), "wss://b");
    assert_eq!(given.connects_to("wss://b", true), "wss://b");
}

#[test]
fn given_an_address_the_csms_set_then_it_is_used_as_is() {
    let given = csms("ws://a", "wss://b");

    assert_eq!(given.connects_to("ws://other", true), "ws://other");
}
