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
    #[error("can't connect to the database in DATABASE_URL: {0}")]
    Connection(#[from] diesel::ConnectionError),
    #[error("a database query failed: {0}")]
    Query(#[from] diesel::result::Error),
    #[error("can't hash the password: {0}")]
    PasswordHashing(#[from] argon2::password_hash::Error),
}
