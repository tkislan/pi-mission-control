use crate::Error;

pub struct Settings {
    pub database_url: String,
    pub username: Option<String>,
    pub password: Option<String>,
}

impl Settings {
    pub fn parse(variable: impl Fn(&str) -> Option<String>) -> Result<Settings, Error> {
        let non_empty = |name: &str| variable(name).filter(|value| !value.is_empty());

        Ok(Settings {
            database_url: non_empty("DATABASE_URL").ok_or(Error::MissingSetting("DATABASE_URL"))?,
            username: non_empty("MISSION_CONTROL_USERNAME"),
            password: non_empty("MISSION_CONTROL_PASSWORD"),
        })
    }
}

#[cfg(test)]
mod tests {
    use std::assert_matches;

    use super::*;

    #[test]
    fn puts_each_variable_in_its_own_field() {
        let settings = Settings::parse(|name| match name {
            "DATABASE_URL" => Some("postgres://host/database".to_owned()),
            "MISSION_CONTROL_USERNAME" => Some("someone".to_owned()),
            "MISSION_CONTROL_PASSWORD" => Some("a secret".to_owned()),
            _ => None,
        })
        .unwrap();

        assert_eq!(settings.database_url, "postgres://host/database");
        assert_eq!(settings.username.as_deref(), Some("someone"));
        assert_eq!(settings.password.as_deref(), Some("a secret"));
    }

    #[test]
    fn treats_an_empty_value_as_missing() {
        let without_url = Settings::parse(|_| Some(String::new()));
        assert_matches!(
            without_url.err(),
            Some(Error::MissingSetting("DATABASE_URL"))
        );

        let only_url = Settings::parse(|name| match name {
            "DATABASE_URL" => Some("postgres://host/database".to_owned()),
            _ => Some(String::new()),
        })
        .unwrap();
        assert_eq!(only_url.username, None);
        assert_eq!(only_url.password, None);
    }
}
