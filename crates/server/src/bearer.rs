use std::sync::LazyLock;

use axum::http::HeaderValue;
use regex::Regex;

static BEARER_REGEX: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new("^(?i:Bearer) +([[:graph:]]+)$").expect("the pattern is a valid regex")
});

pub fn bearer_value(header: &HeaderValue) -> Option<&str> {
    let (_, [value]) = BEARER_REGEX.captures(header.to_str().ok()?)?.extract();
    Some(value)
}

#[cfg(test)]
#[path = "bearer_tests.rs"]
mod tests;
