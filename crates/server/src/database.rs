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
