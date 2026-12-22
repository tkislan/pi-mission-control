use argon2::{Argon2, PasswordHasher};
use diesel::dsl::exists;
use diesel::prelude::*;
use diesel_async::{AsyncPgConnection, RunQueryDsl};

use crate::Error;
use crate::schema::users;
use crate::settings::Settings;

pub const MINIMUM_PASSWORD_CHARACTERS: usize = 15;

pub async fn create_if_no_users(
    connection: &mut AsyncPgConnection,
    settings: &Settings,
) -> Result<(), Error> {
    let has_users: bool = diesel::select(exists(users::table.select(users::id)))
        .get_result(connection)
        .await?;
    if has_users {
        return Ok(());
    }

    let username = settings
        .username
        .as_deref()
        .ok_or(Error::MissingSetting("MISSION_CONTROL_USERNAME"))?;
    let password = settings
        .password
        .as_deref()
        .ok_or(Error::MissingSetting("MISSION_CONTROL_PASSWORD"))?;
    if password.chars().count() < MINIMUM_PASSWORD_CHARACTERS {
        return Err(Error::PasswordTooShort);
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

// Every test needs the multi-thread runtime: migrations panic on the current-thread one.
#[cfg(test)]
mod tests {
    use std::assert_matches;

    use argon2::PasswordVerifier;
    use diesel_async::AsyncConnection;

    use super::*;
    use crate::database;

    async fn empty_database(name: &str) -> AsyncPgConnection {
        let url = std::env::var("DATABASE_URL")
            .expect("DATABASE_URL must point to a running Postgres server");
        let mut server = AsyncPgConnection::establish(&url).await.unwrap();
        diesel::sql_query(format!("DROP DATABASE IF EXISTS {name} WITH (FORCE)"))
            .execute(&mut server)
            .await
            .unwrap();
        diesel::sql_query(format!("CREATE DATABASE {name}"))
            .execute(&mut server)
            .await
            .unwrap();

        let (server_url, _) = url.rsplit_once('/').unwrap();
        database::connect(&format!("{server_url}/{name}"))
            .await
            .unwrap()
    }

    fn settings(username: Option<&str>, password: Option<&str>) -> Settings {
        Settings {
            database_url: String::new(),
            username: username.map(str::to_owned),
            password: password.map(str::to_owned),
        }
    }

    async fn users(connection: &mut AsyncPgConnection) -> Vec<(String, String)> {
        users::table
            .select((users::username, users::password_hash))
            .load(connection)
            .await
            .unwrap()
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn creates_the_first_account() {
        let mut connection = empty_database("creates_the_first_account").await;

        create_if_no_users(
            &mut connection,
            &settings(Some("someone"), Some("fifteen letters")),
        )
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

    #[tokio::test(flavor = "multi_thread")]
    async fn changes_nothing_once_a_user_exists() {
        let mut connection = empty_database("changes_nothing_once_a_user_exists").await;
        create_if_no_users(
            &mut connection,
            &settings(Some("someone"), Some("fifteen letters")),
        )
        .await
        .unwrap();
        let first = users(&mut connection).await;

        create_if_no_users(
            &mut connection,
            &settings(Some("someone else"), Some("another password")),
        )
        .await
        .unwrap();
        create_if_no_users(&mut connection, &settings(None, None))
            .await
            .unwrap();

        assert_eq!(first.len(), 1);
        assert_eq!(users(&mut connection).await, first);
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn requires_a_username_and_a_password() {
        let mut connection = empty_database("requires_a_username_and_a_password").await;

        let without_username =
            create_if_no_users(&mut connection, &settings(None, Some("fifteen letters"))).await;
        let without_password =
            create_if_no_users(&mut connection, &settings(Some("someone"), None)).await;

        assert_matches!(
            without_username,
            Err(Error::MissingSetting("MISSION_CONTROL_USERNAME"))
        );
        assert_matches!(
            without_password,
            Err(Error::MissingSetting("MISSION_CONTROL_PASSWORD"))
        );
        assert!(users(&mut connection).await.is_empty());
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn counts_characters_in_the_password_not_bytes() {
        let mut connection = empty_database("counts_characters_in_the_password_not_bytes").await;

        let result = create_if_no_users(
            &mut connection,
            &settings(Some("someone"), Some(&"é".repeat(14))),
        )
        .await;

        assert_matches!(result, Err(Error::PasswordTooShort));
        assert!(users(&mut connection).await.is_empty());
    }
}
