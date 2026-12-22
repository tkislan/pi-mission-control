mod database;
mod first_account;
mod schema;
mod settings;
#[cfg(test)]
mod test_database;

use std::process::ExitCode;

use settings::Settings;

#[derive(Debug, thiserror::Error)]
enum Error {
    #[error("{0} is missing or empty")]
    MissingSetting(&'static str),
    #[error(
        "MISSION_CONTROL_PASSWORD must have at least {} characters",
        first_account::MINIMUM_PASSWORD_CHARACTERS
    )]
    PasswordTooShort,
    #[error("{0} contains a control character, such as a line break at its end")]
    ControlCharacter(&'static str),
    #[error("MISSION_CONTROL_USERNAME starts or ends with whitespace")]
    WhitespaceAroundUsername,
    #[error("can't connect to the database in DATABASE_URL: {0}")]
    Connection(#[from] diesel::ConnectionError),
    #[error("can't apply the database migrations: {0}")]
    Migration(Box<dyn std::error::Error + Send + Sync>),
    #[error("a database query failed: {0}")]
    Query(#[from] diesel::result::Error),
    #[error("can't hash the password: {0}")]
    PasswordHashing(#[from] argon2::password_hash::Error),
}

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
    let settings = Settings::parse(|name| std::env::var(name).ok())?;
    let mut connection = database::connect(&settings.database_url).await?;
    first_account::create_if_no_users(&mut connection, &settings).await
}
