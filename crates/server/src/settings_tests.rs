use std::assert_matches;

use super::*;

const KEY_OF_32_BYTES: &str = "0123456789abcdef0123456789abcdef";

#[test]
fn puts_each_variable_in_its_own_field() {
    let settings = Settings::parse(|name| match name {
        "DATABASE_URL" => Ok("postgres://host/database".to_owned()),
        "MISSION_CONTROL_ADDRESS" => Ok("0.0.0.0:80".to_owned()),
        "MISSION_CONTROL_SIGNING_KEY" => Ok(KEY_OF_32_BYTES.to_owned()),
        "MISSION_CONTROL_USERNAME" => Ok("someone".to_owned()),
        "MISSION_CONTROL_PASSWORD" => Ok("a secret".to_owned()),
        _ => Err(VarError::NotPresent),
    })
    .unwrap();

    assert_eq!(settings.database_url, "postgres://host/database");
    assert_eq!(settings.address, SocketAddr::from(([0, 0, 0, 0], 80)));
    assert_eq!(settings.username.as_deref(), Some("someone"));
    assert_eq!(settings.password.as_deref(), Some("a secret"));
}

#[test]
fn treats_an_empty_value_as_missing() {
    let parse_with_empty = |empty: &[&str]| {
        Settings::parse(|name| match name {
            _ if empty.contains(&name) => Ok(String::new()),
            "MISSION_CONTROL_ADDRESS" => Ok("0.0.0.0:80".to_owned()),
            _ => Ok(KEY_OF_32_BYTES.to_owned()),
        })
    };

    for required in [
        "DATABASE_URL",
        "MISSION_CONTROL_ADDRESS",
        "MISSION_CONTROL_SIGNING_KEY",
    ] {
        let error = parse_with_empty(&[required]).err();
        assert_matches!(error, Some(Error::MissingSetting(name)) if name == required);
    }

    let only_required =
        parse_with_empty(&["MISSION_CONTROL_USERNAME", "MISSION_CONTROL_PASSWORD"]).unwrap();
    assert_eq!(only_required.username, None);
    assert_eq!(only_required.password, None);
}

#[test]
fn refuses_port_0() {
    let settings = Settings::parse(|name| match name {
        "MISSION_CONTROL_ADDRESS" => Ok("127.0.0.1:0".to_owned()),
        _ => Ok("a value".to_owned()),
    });

    assert_matches!(settings.err(), Some(Error::PortZero));
}

#[test]
fn refuses_a_signing_key_below_32_bytes() {
    let settings = Settings::parse(|name| match name {
        "MISSION_CONTROL_ADDRESS" => Ok("0.0.0.0:80".to_owned()),
        "MISSION_CONTROL_SIGNING_KEY" => Ok(KEY_OF_32_BYTES[1..].to_owned()),
        _ => Ok("a value".to_owned()),
    });

    assert_matches!(
        settings.err(),
        Some(Error::SigningKeyTooShort { minimum: 32 })
    );
}

#[test]
fn refuses_a_value_that_is_not_utf8() {
    let settings = Settings::parse(|name| match name {
        "MISSION_CONTROL_ADDRESS" => Ok("0.0.0.0:80".to_owned()),
        "MISSION_CONTROL_SIGNING_KEY" => Ok(KEY_OF_32_BYTES.to_owned()),
        "MISSION_CONTROL_PASSWORD" => Err(VarError::NotUnicode("not UTF-8".into())),
        _ => Ok("a value".to_owned()),
    });

    assert_matches!(
        settings.err(),
        Some(Error::NotUnicode("MISSION_CONTROL_PASSWORD"))
    );
}
