use argon2::password_hash::Error::PasswordInvalid;
use argon2::{Argon2, Params, PasswordHasher, PasswordVerifier};

use crate::error::Error;

// OWASP rates these settings as strong as Argon2's defaults, which take 19 MiB for each hash.
const MEMORY_KIB: u32 = 7 * 1024;
const PASSES: u32 = 5;
const LANES: u32 = 1;

pub fn hash(password: &str) -> Result<String, Error> {
    let settings =
        Params::new(MEMORY_KIB, PASSES, LANES, None).expect("the settings are in Argon2's limits");
    let hash = Argon2::from(settings).hash_password(password.as_bytes())?;
    Ok(hash.to_string())
}

pub fn matches(password: &str, hash: &str) -> Result<bool, Error> {
    // `verify_password` takes its settings from `hash`, not from this default.
    match Argon2::default().verify_password(password.as_bytes(), hash) {
        Ok(()) => Ok(true),
        Err(PasswordInvalid) => Ok(false),
        Err(error) => Err(error.into()),
    }
}
