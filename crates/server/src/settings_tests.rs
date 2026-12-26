use std::assert_matches;

use super::*;

#[test]
fn puts_each_variable_in_its_own_field() {
    let settings = Settings::parse(|name| match name {
        "DATABASE_URL" => Ok("postgres://host/database".to_owned()),
        "MISSION_CONTROL_ADDRESS" => Ok("0.0.0.0:80".to_owned()),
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
    let without_url = Settings::parse(|_| Ok(String::new()));
    assert_matches!(
        without_url.err(),
        Some(Error::MissingSetting("DATABASE_URL"))
    );

    let without_address = Settings::parse(|name| match name {
        "DATABASE_URL" => Ok("postgres://host/database".to_owned()),
        _ => Ok(String::new()),
    });
    assert_matches!(
        without_address.err(),
        Some(Error::MissingSetting("MISSION_CONTROL_ADDRESS"))
    );

    let only_required = Settings::parse(|name| match name {
        "DATABASE_URL" => Ok("postgres://host/database".to_owned()),
        "MISSION_CONTROL_ADDRESS" => Ok("0.0.0.0:80".to_owned()),
        _ => Ok(String::new()),
    })
    .unwrap();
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
fn refuses_a_value_that_is_not_utf8() {
    let settings = Settings::parse(|name| match name {
        "MISSION_CONTROL_ADDRESS" => Ok("0.0.0.0:80".to_owned()),
        "MISSION_CONTROL_PASSWORD" => Err(VarError::NotUnicode("not UTF-8".into())),
        _ => Ok("a value".to_owned()),
    });

    assert_matches!(
        settings.err(),
        Some(Error::NotUnicode("MISSION_CONTROL_PASSWORD"))
    );
}
