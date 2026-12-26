use super::*;

#[test]
fn given_text_at_the_limit_when_wrapped_then_accepted() {
    let text = "abc";

    let wrapped = CiString::<3>::new(text);

    assert!(wrapped.is_ok());
}

#[test]
fn given_text_over_the_limit_when_wrapped_then_refused_with_its_length() {
    let text = "abcd";

    let error = CiString::<3>::new(text).unwrap_err();

    assert_eq!(error.to_string(), "\"abcd\" is longer than 3 characters");
}

#[test]
fn given_json_strings_when_decoded_then_the_limit_checked() {
    let texts = ["\"abc\"", "\"abcd\""];

    let decoded = texts.map(|text| serde_json::from_str::<CiString<3>>(text).is_ok());

    assert_eq!(decoded, [true, false]);
}

#[test]
fn given_shared_text_over_the_limit_when_wrapped_then_refused_as_an_owned_one_would_be() {
    let texts = ["abc", "abcd"];

    let shared = texts.map(|text| CiString::<3>::shared(text).ok());

    assert_eq!(shared, [CiString::new("abc").ok(), None]);
}

#[test]
fn given_shared_text_when_encoded_then_the_same_json_as_owned_text() {
    let shared = CiString::<3>::shared("abc").unwrap();

    let json = serde_json::to_string(&shared).unwrap();

    assert_eq!(
        json,
        serde_json::to_string(&CiString::<3>::new("abc").unwrap()).unwrap()
    );
}
