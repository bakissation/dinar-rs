//! The JSON form, a whole number of centimes.
#![cfg(feature = "serde")]

use dinar::Dinar;

#[test]
fn an_amount_is_a_number_of_centimes() {
    let amount = Dinar::from_centimes(-80_650).unwrap();
    assert_eq!(serde_json::to_string(&amount).unwrap(), "-80650");
    assert_eq!(serde_json::from_str::<Dinar>("-80650").unwrap(), amount);
}

#[test]
fn anything_else_is_refused() {
    for text in [
        "806.5",
        "80650.0",
        "\"80650\"",
        "9007199254740992",
        "-9007199254740992",
        "null",
    ] {
        assert!(serde_json::from_str::<Dinar>(text).is_err(), "{text}");
    }
}
