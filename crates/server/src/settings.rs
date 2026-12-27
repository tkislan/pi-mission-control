use std::env::VarError;
use std::net::SocketAddr;

use crate::error::Error;
use crate::token::SigningKey;

pub struct Settings {
    pub database_url: String,
    pub address: SocketAddr,
    pub signing_key: SigningKey,
    pub username: Option<String>,
    pub password: Option<String>,
}

impl Settings {
    /// Reads each setting through `variable`, which is `std::env::var` outside tests. A debug build
    /// uses the development value of a variable that isn't set.
    pub fn parse(
        variable: impl Fn(&'static str) -> Result<String, VarError>,
    ) -> Result<Settings, Error> {
        let setting = |name| match variable(name) {
            Ok(value) => Ok(Some(value).filter(|value| !value.is_empty())),
            Err(VarError::NotPresent) => Ok(development_value(name).map(str::to_owned)),
            // VarError isn't passed on, because its message contains the value.
            Err(VarError::NotUnicode(_)) => Err(Error::NotUnicode(name)),
        };

        let database_url = setting("DATABASE_URL")?.ok_or(Error::MissingSetting("DATABASE_URL"))?;
        let address: SocketAddr = setting("MISSION_CONTROL_ADDRESS")?
            .ok_or(Error::MissingSetting("MISSION_CONTROL_ADDRESS"))?
            .parse()?;
        if address.port() == 0 {
            return Err(Error::PortZero);
        }
        let signing_key = setting("MISSION_CONTROL_SIGNING_KEY")?
            .ok_or(Error::MissingSetting("MISSION_CONTROL_SIGNING_KEY"))?;

        Ok(Settings {
            database_url,
            address,
            signing_key: SigningKey::new(&signing_key)?,
            username: setting("MISSION_CONTROL_USERNAME")?,
            password: setting("MISSION_CONTROL_PASSWORD")?,
        })
    }
}

/// The settings `cargo run` and the tests use when a variable isn't set.
///
/// `DATABASE_URL` matches `compose.yaml`. The secrets are public, so release builds must not
/// contain them.
#[cfg(debug_assertions)]
pub fn development_value(name: &str) -> Option<&'static str> {
    match name {
        "DATABASE_URL" => Some("postgres://postgres:postgres@localhost:5432/pi_mission_control"),
        "MISSION_CONTROL_ADDRESS" => Some("127.0.0.1:3000"),
        "MISSION_CONTROL_SIGNING_KEY" => Some("local-development-signing-key-not-secret"),
        "MISSION_CONTROL_USERNAME" => Some("dev"),
        "MISSION_CONTROL_PASSWORD" => Some("local-development"),
        _ => None,
    }
}

#[cfg(not(debug_assertions))]
pub fn development_value(_name: &str) -> Option<&'static str> {
    None
}

#[cfg(test)]
#[path = "settings_tests.rs"]
mod tests;
