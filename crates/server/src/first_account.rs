use argon2::{Argon2, PasswordHasher};
use diesel::dsl::exists;
use diesel::prelude::*;
use diesel_async::{AsyncPgConnection, RunQueryDsl};

use crate::error::Error;
use crate::schema::users;

const MINIMUM_PASSWORD_CHARACTERS: usize = 15;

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
    diesel::insert_into(users::table)
        .values((
            users::username.eq(username),
            users::password_hash.eq(password_hash),
        ))
        .execute(connection)
        .await?;
    tracing::info!("created the first account");

    Ok(())
}

#[cfg(test)]
mod tests {
    use std::assert_matches;

    use argon2::PasswordVerifier;

    use super::*;
    use crate::test_database::TestDatabase;

    async fn users(connection: &mut AsyncPgConnection) -> Vec<(String, String)> {
        users::table
            .select((users::username, users::password_hash))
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
    }

    #[tokio::test]
    async fn changes_nothing_once_a_user_exists() {
        let database = TestDatabase::create().await;
        let mut connection = database.connect().await;
        create_if_no_users(&mut connection, Some("someone"), Some("fifteen letters"))
            .await
            .unwrap();
        let first = users(&mut connection).await;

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
