use diesel_async::{AsyncConnection, AsyncMigrationHarness, AsyncPgConnection};
use diesel_migrations::{EmbeddedMigrations, MigrationHarness, embed_migrations};

use crate::Error;

const MIGRATIONS: EmbeddedMigrations = embed_migrations!();

pub async fn connect(url: &str) -> Result<AsyncPgConnection, Error> {
    let connection = AsyncPgConnection::establish(url).await?;

    let mut harness = AsyncMigrationHarness::new(connection);
    harness
        .run_pending_migrations(MIGRATIONS)
        .map_err(Error::Migration)?;

    Ok(harness.into_inner())
}

#[cfg(test)]
mod tests {
    use diesel::prelude::*;
    use diesel_async::RunQueryDsl;

    use super::*;
    use crate::schema::users;
    use crate::test_database::TestDatabase;

    // diesel-async runs migrations in `block_in_place`, which panics on the current-thread runtime.
    #[tokio::test(flavor = "multi_thread")]
    async fn applies_the_migrations_to_an_empty_database() {
        let database = TestDatabase::empty().await;

        let mut connection = connect(&database.url()).await.unwrap();

        let users: i64 = users::table
            .count()
            .get_result(&mut connection)
            .await
            .unwrap();
        assert_eq!(users, 0);
    }
}
