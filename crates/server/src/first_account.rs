use std::fmt::Write;

use diesel::dsl::exists;
use diesel::prelude::*;
use diesel_async::{AsyncConnection, AsyncPgConnection, RunQueryDsl};
use protocol::MAXIMUM_USERNAME_CHARACTERS;
use uuid::Uuid;

use crate::error::Error;
use crate::password;
use crate::schema::{api_keys, users};

const MINIMUM_PASSWORD_CHARACTERS: usize = 15;
const KEY_BYTES: usize = 32;

pub async fn create_if_no_users(
    connection: &mut AsyncPgConnection,
    username: Option<&str>,
    password: Option<&str>,
) -> Result<(), Error> {
    let has_users: bool = diesel::select(exists(users::table.select(users::id)))
        .get_result(connection)
        .await?;
    if has_users {
        return Ok(());
    }

    let username = username.ok_or(Error::MissingSetting("MISSION_CONTROL_USERNAME"))?;
    let password = password.ok_or(Error::MissingSetting("MISSION_CONTROL_PASSWORD"))?;
    if username.contains(char::is_control) {
        return Err(Error::ControlCharacter("MISSION_CONTROL_USERNAME"));
    }
    if username.trim() != username {
        return Err(Error::WhitespaceAroundUsername);
    }
    if username.chars().count() > MAXIMUM_USERNAME_CHARACTERS {
        return Err(Error::UsernameSettingTooLong);
    }
    if password.contains(char::is_control) {
        return Err(Error::ControlCharacter("MISSION_CONTROL_PASSWORD"));
    }
    if password.chars().count() < MINIMUM_PASSWORD_CHARACTERS {
        return Err(Error::PasswordTooShort {
            minimum: MINIMUM_PASSWORD_CHARACTERS,
        });
    }

    let password_hash = password::hash(password)?;
    let key = generate_key()?;
    connection
        .transaction::<_, Error, _>(async |connection| {
            let user_id: Uuid = diesel::insert_into(users::table)
                .values((
                    users::username.eq(username),
                    users::password_hash.eq(password_hash),
                ))
                .returning(users::id)
                .get_result(connection)
                .await?;
            diesel::insert_into(api_keys::table)
                .values((api_keys::user_id.eq(user_id), api_keys::key.eq(key)))
                .execute(connection)
                .await?;
            Ok(())
        })
        .await?;
    tracing::info!("created the first account, and an API key for it in the table api_keys");

    Ok(())
}

fn generate_key() -> Result<String, getrandom::Error> {
    let mut bytes = [0; KEY_BYTES];
    getrandom::fill(&mut bytes)?;

    let mut key = String::with_capacity(2 * KEY_BYTES);
    for byte in bytes {
        write!(key, "{byte:02x}").expect("writing to a String can't fail");
    }
    Ok(key)
}

#[cfg(test)]
#[path = "first_account_tests.rs"]
mod tests;
