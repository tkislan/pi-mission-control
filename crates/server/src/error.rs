use axum::extract::rejection::JsonRejection;
use axum::http::StatusCode;
use axum::http::header::WWW_AUTHENTICATE;
use axum::response::{IntoResponse, Response};
use diesel_async::pooled_connection::deadpool::PoolError;
use protocol::{CallError, FailureReason};

const FAILED_OPERATION_CODE: i32 = 1;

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
    #[error("the file is larger than a call can transfer")]
    BodyTooLarge,
    #[error("can't read the request body: {0}")]
    UnreadableBody(axum::Error),
    #[error(transparent)]
    InvalidJson(#[from] JsonRejection),
    #[error("the prompt is larger than 1 MiB")]
    PromptTooLarge,
    #[error("the host isn't connected")]
    HostNotConnected,
    #[error("the host disconnected during the call, and the operation may still have happened")]
    HostDisconnected,
    #[error("the call wasn't answered in time, and the operation may still have happened")]
    CallTimedOut,
    #[error("{}", .0.message)]
    Call(CallError),
    #[error("the host's answer is invalid")]
    InvalidAnswer,
    #[error("the host's result doesn't fit the call")]
    WrongResult,
}

impl IntoResponse for Error {
    fn into_response(self) -> Response {
        let status = match &self {
            Error::InvalidApiKey => {
                let headers = [(WWW_AUTHENTICATE, "Bearer")];
                return (StatusCode::UNAUTHORIZED, headers, self.to_string()).into_response();
            }
            Error::BodyTooLarge | Error::PromptTooLarge => StatusCode::PAYLOAD_TOO_LARGE,
            Error::UnreadableBody(_) => StatusCode::BAD_REQUEST,
            Error::InvalidJson(rejection) => rejection.status(),
            Error::HostNotConnected | Error::HostDisconnected => StatusCode::SERVICE_UNAVAILABLE,
            Error::CallTimedOut => StatusCode::GATEWAY_TIMEOUT,
            Error::Call(error) => call_status(error.code, error.data.as_ref()),
            Error::InvalidAnswer | Error::WrongResult => StatusCode::BAD_GATEWAY,
            _ => {
                tracing::error!("{self}");
                return StatusCode::INTERNAL_SERVER_ERROR.into_response();
            }
        };
        (status, self.to_string()).into_response()
    }
}

fn call_status(code: i32, reason: Option<&FailureReason>) -> StatusCode {
    let (FAILED_OPERATION_CODE, Some(reason)) = (code, reason) else {
        return StatusCode::BAD_GATEWAY;
    };
    match reason {
        FailureReason::NotFound => StatusCode::NOT_FOUND,
        FailureReason::AlreadyExists | FailureReason::NotEmpty | FailureReason::WrongType => {
            StatusCode::CONFLICT
        }
        FailureReason::PermissionDenied => StatusCode::FORBIDDEN,
        FailureReason::TooLarge => StatusCode::PAYLOAD_TOO_LARGE,
        FailureReason::Other => StatusCode::BAD_GATEWAY,
    }
}
