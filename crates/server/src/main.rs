mod error;
mod first_account;
mod schema;
mod settings;
#[cfg(test)]
mod test_database;

use std::process::ExitCode;

use diesel_async::{AsyncConnection, AsyncPgConnection};
use error::Error;
use settings::Settings;

#[tokio::main]
async fn main() -> ExitCode {
    tracing_subscriber::fmt().init();

    match start().await {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            tracing::error!("{error}");
            ExitCode::FAILURE
        }
    }
}

async fn start() -> Result<(), Error> {
    let settings = Settings::parse(settings::variable)?;
    let mut connection = AsyncPgConnection::establish(&settings.database_url).await?;
    first_account::create_if_no_users(
        &mut connection,
        settings.username.as_deref(),
        settings.password.as_deref(),
    )
    .await
}
