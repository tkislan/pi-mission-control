use axum::http::StatusCode;
use axum::http::header::WWW_AUTHENTICATE;
use axum::response::{IntoResponse, Response};
use diesel_async::pooled_connection::deadpool::PoolError;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("{0} is missing or empty")]
    MissingSetting(&'static str),
    #[error("{0} isn't valid UTF-8")]
    NotUnicode(&'static str),
    #[error("MISSION_CONTROL_PASSWORD must have at least {minimum} characters")]
    PasswordTooShort { minimum: usize },
    #[error("{0} contains a control character, such as a line break at its end")]
    ControlCharacter(&'static str),
    #[error("MISSION_CONTROL_USERNAME starts or ends with whitespace")]
    WhitespaceAroundUsername,
    #[error("MISSION_CONTROL_ADDRESS isn't an IP address and a port, such as 0.0.0.0:3000")]
    InvalidAddress(#[from] std::net::AddrParseError),
    #[error("MISSION_CONTROL_ADDRESS must have a port other than 0")]
    PortZero,
    #[error("can't listen on the address in MISSION_CONTROL_ADDRESS: {0}")]
    Listening(#[from] std::io::Error),
    #[error("can't connect to the database in DATABASE_URL: {0}")]
    Connection(#[from] PoolError),
    #[error("a database query failed: {0}")]
    Query(#[from] diesel::result::Error),
    #[error("can't hash the password: {0}")]
    PasswordHashing(#[from] argon2::password_hash::Error),
    #[error("can't generate an API key: {0}")]
    KeyGeneration(#[from] getrandom::Error),
    #[error("the API key is missing or unknown")]
    InvalidApiKey,
}

impl IntoResponse for Error {
    fn into_response(self) -> Response {
        if let Error::InvalidApiKey = self {
            let headers = [(WWW_AUTHENTICATE, "Bearer")];
            return (StatusCode::UNAUTHORIZED, headers, self.to_string()).into_response();
        }

        tracing::error!("{self}");
        StatusCode::INTERNAL_SERVER_ERROR.into_response()
    }
}
