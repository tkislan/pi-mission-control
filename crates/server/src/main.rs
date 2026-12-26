mod api_key;
mod app;
mod calls;
#[cfg(test)]
mod calls_tests;
mod error;
mod files;
#[cfg(test)]
mod files_tests;
mod first_account;
mod hosts;
#[cfg(test)]
mod hosts_tests;
mod schema;
mod settings;
#[cfg(test)]
mod test_database;
#[cfg(test)]
mod test_server;

use std::process::ExitCode;
use std::time::Duration;

use app::App;
use error::Error;
use settings::Settings;
use tokio::net::TcpListener;

const HOST_SILENCE_LIMIT: Duration = Duration::from_secs(60);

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
    let settings = Settings::parse(std::env::var)?;
    let app = App::new(&settings.database_url, HOST_SILENCE_LIMIT);
    first_account::create_if_no_users(
        &mut *app.pool.get().await?,
        settings.username.as_deref(),
        settings.password.as_deref(),
    )
    .await?;

    let listener = TcpListener::bind(settings.address).await?;
    tracing::info!("listening on {}", settings.address);
    app::serve(listener, app).await?;
    Ok(())
}
