use std::fmt::Write;

use argon2::{Argon2, PasswordHasher};
use diesel::dsl::exists;
use diesel::prelude::*;
use diesel_async::{AsyncConnection, AsyncPgConnection, RunQueryDsl};
use uuid::Uuid;

use crate::error::Error;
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
    if password.contains(char::is_control) {
        return Err(Error::ControlCharacter("MISSION_CONTROL_PASSWORD"));
    }
    if password.chars().count() < MINIMUM_PASSWORD_CHARACTERS {
        return Err(Error::PasswordTooShort {
            minimum: MINIMUM_PASSWORD_CHARACTERS,
        });
    }

    let password_hash = Argon2::default()
        .hash_password(password.as_bytes())?
        .to_string();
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
mod tests {
    use std::assert_matches;
    use std::io::Read;
    use std::sync::Arc;

    use argon2::PasswordVerifier;
    use tracing::subscriber::NoSubscriber;
    use tracing::{Dispatch, Level};

    use super::*;
    use crate::test_database::TestDatabase;

    async fn users(connection: &mut AsyncPgConnection) -> Vec<(String, String)> {
        users::table
            .select((users::username, users::password_hash))
            .load(connection)
            .await
            .unwrap()
    }

    async fn keys(connection: &mut AsyncPgConnection) -> Vec<String> {
        api_keys::table
            .select(api_keys::key)
            .load(connection)
            .await
            .unwrap()
    }

    #[tokio::test]
    async fn creates_the_first_account() {
        let database = TestDatabase::create().await;
        let mut connection = database.connect().await;

        create_if_no_users(&mut connection, Some("someone"), Some("fifteen letters"))
            .await
            .unwrap();

        let users = users(&mut connection).await;
        assert_eq!(users.len(), 1);
        let (username, password_hash) = &users[0];
        assert_eq!(username, "someone");
        assert!(password_hash.starts_with("$argon2id$"));
        Argon2::default()
            .verify_password(b"fifteen letters", password_hash.as_str())
            .unwrap();

        let keys = keys(&mut connection).await;
        assert_eq!(keys.len(), 1);
        assert_eq!(keys[0].len(), 64);
        assert!(keys[0].bytes().all(|byte| byte.is_ascii_hexdigit()));
        assert_ne!(keys[0], generate_key().unwrap(), "the key isn't random");
    }

    #[tokio::test]
    async fn keeps_the_api_key_out_of_the_log() {
        let database = TestDatabase::create().await;
        let mut connection = database.connect().await;
        let (mut reader, writer) = std::io::pipe().unwrap();
        let subscriber = tracing_subscriber::fmt()
            .with_max_level(Level::TRACE)
            .with_writer(Arc::new(writer))
            .finish();

        // With a single subscriber, tracing drops a line if another test's thread logs it first.
        let _second_subscriber = Dispatch::new(NoSubscriber::default());
        let logging = tracing::subscriber::set_default(subscriber);
        create_if_no_users(&mut connection, Some("someone"), Some("fifteen letters"))
            .await
            .unwrap();
        drop(logging);

        let mut log = String::new();
        reader.read_to_string(&mut log).unwrap();
        assert!(log.contains("created the first account"), "got {log}");
        assert!(
            !log.contains(&keys(&mut connection).await[0]),
            "the key is in the log"
        );
    }

    #[tokio::test]
    async fn changes_nothing_once_a_user_exists() {
        let database = TestDatabase::create().await;
        let mut connection = database.connect().await;
        create_if_no_users(&mut connection, Some("someone"), Some("fifteen letters"))
            .await
            .unwrap();
        let first = users(&mut connection).await;
        let first_keys = keys(&mut connection).await;

        create_if_no_users(
            &mut connection,
            Some("someone else"),
            Some("another password"),
        )
        .await
        .unwrap();
        create_if_no_users(&mut connection, None, None)
            .await
            .unwrap();

        assert_eq!(first.len(), 1);
        assert_eq!(users(&mut connection).await, first);
        assert_eq!(first_keys.len(), 1);
        assert_eq!(keys(&mut connection).await, first_keys);
    }

    #[tokio::test]
    async fn requires_a_username_and_a_password() {
        let database = TestDatabase::create().await;
        let mut connection = database.connect().await;

        let without_username =
            create_if_no_users(&mut connection, None, Some("fifteen letters")).await;
        let without_password = create_if_no_users(&mut connection, Some("someone"), None).await;

        assert_matches!(
            without_username,
            Err(Error::MissingSetting("MISSION_CONTROL_USERNAME"))
        );
        assert_matches!(
            without_password,
            Err(Error::MissingSetting("MISSION_CONTROL_PASSWORD"))
        );
        assert_eq!(users(&mut connection).await, []);
    }

    #[tokio::test]
    async fn counts_characters_in_the_password_not_bytes() {
        let database = TestDatabase::create().await;
        let mut connection = database.connect().await;

        let result =
            create_if_no_users(&mut connection, Some("someone"), Some(&"é".repeat(14))).await;

        assert_matches!(result, Err(Error::PasswordTooShort { minimum: 15 }));
        assert_eq!(users(&mut connection).await, []);
    }

    #[tokio::test]
    async fn refuses_control_characters() {
        let database = TestDatabase::create().await;
        let mut connection = database.connect().await;

        for username in ["someone\n", "some\u{85}one"] {
            let result =
                create_if_no_users(&mut connection, Some(username), Some("fifteen letters")).await;

            assert_matches!(
                result,
                Err(Error::ControlCharacter("MISSION_CONTROL_USERNAME")),
                "username {username:?}"
            );
        }
        for password in ["fifteen letters\n", "fifteen\u{85}letters"] {
            let result = create_if_no_users(&mut connection, Some("someone"), Some(password)).await;

            assert_matches!(
                result,
                Err(Error::ControlCharacter("MISSION_CONTROL_PASSWORD")),
                "password {password:?}"
            );
        }
        assert_eq!(users(&mut connection).await, []);
    }

    #[tokio::test]
    async fn refuses_whitespace_around_the_username() {
        let database = TestDatabase::create().await;
        let mut connection = database.connect().await;

        for username in [" someone", "someone ", "   "] {
            let result =
                create_if_no_users(&mut connection, Some(username), Some("fifteen letters")).await;

            assert_matches!(
                result,
                Err(Error::WhitespaceAroundUsername),
                "username {username:?}"
            );
        }
        assert_eq!(users(&mut connection).await, []);
    }

    #[tokio::test]
    async fn keeps_spaces_in_the_username_and_around_the_password() {
        let database = TestDatabase::create().await;
        let mut connection = database.connect().await;

        create_if_no_users(&mut connection, Some("some one"), Some(" 13 characters "))
            .await
            .unwrap();

        let users = users(&mut connection).await;
        assert_eq!(users.len(), 1);
        let (username, password_hash) = &users[0];
        assert_eq!(username, "some one");
        Argon2::default()
            .verify_password(b" 13 characters ", password_hash.as_str())
            .unwrap();
    }

    #[cfg(debug_assertions)]
    #[tokio::test]
    async fn accepts_the_development_values() {
        use crate::settings::development_value;

        let database = TestDatabase::create().await;
        let mut connection = database.connect().await;

        create_if_no_users(
            &mut connection,
            development_value("MISSION_CONTROL_USERNAME"),
            development_value("MISSION_CONTROL_PASSWORD"),
        )
        .await
        .unwrap();
    }
}
