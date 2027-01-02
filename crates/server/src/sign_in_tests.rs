use std::time::Instant;

use reqwest::header::SET_COOKIE;
use reqwest::{RequestBuilder, Response, StatusCode};
use serde_json::{Value, json};
use tokio_tungstenite::connect_async;
use tokio_tungstenite::tungstenite::{self, client::ClientRequestBuilder};

use super::*;
use crate::test_server::{
    LONG_SILENCE, PASSWORD, TestServer, USERNAME, receive, response, start_request, status_and_text,
};

const DAY: u64 = 86_400;

fn sign_in(server: &TestServer, username: &str, password: &str) -> RequestBuilder {
    reqwest::Client::new()
        .post(format!("http://{}/api/sign-in", server.address))
        .json(&json!({"username": username, "password": password}))
}

fn me(server: &TestServer, cookie: Option<&str>, authorization: Option<String>) -> RequestBuilder {
    let mut request = reqwest::Client::new().get(format!("http://{}/api/me", server.address));
    if let Some(token) = cookie {
        request = request.header("Cookie", format!("other=1; sign_in={token}"));
    }
    if let Some(value) = authorization {
        request = request.header("Authorization", value);
    }
    request
}

async fn answer(request: RequestBuilder) -> Response {
    response(start_request(request)).await
}

fn bearer(token: &str) -> String {
    format!("Bearer {token}")
}

fn token_with(server: &TestServer, change: impl FnOnce(&mut Claims)) -> String {
    let mut claims = server.signing_key.verify(&server.token).unwrap();
    change(&mut claims);
    server.signing_key.sign(&claims)
}

fn claims_in_cookie(server: &TestServer, response: &Response) -> Claims {
    let cookie = response.headers()[SET_COOKIE].to_str().unwrap();
    let token = Cookie::parse(cookie).unwrap().value().to_owned();
    server.signing_key.verify(&token).unwrap()
}

#[tokio::test(flavor = "multi_thread")]
async fn signs_in_with_a_password_and_sets_a_cookie_with_a_token() {
    let server = TestServer::start(LONG_SILENCE).await;
    let other_sign_in = server.signing_key.verify(&server.token).unwrap();

    let response = answer(sign_in(&server, USERNAME, PASSWORD)).await;

    assert_eq!(response.status(), StatusCode::OK);
    let cookie = response.headers()[SET_COOKIE].to_str().unwrap();
    let mut attributes: Vec<&str> = cookie.split("; ").skip(1).collect();
    attributes.sort_unstable();
    assert_eq!(
        attributes,
        [
            "HttpOnly",
            "Max-Age=604800",
            "Path=/",
            "SameSite=Strict",
            "Secure"
        ]
    );
    let claims = claims_in_cookie(&server, &response);
    assert_eq!(claims.user_id, other_sign_in.user_id);
    assert_ne!(claims.sign_in_id, other_sign_in.sign_in_id);
    assert_eq!(claims.username, "someone");
    assert!(get_current_timestamp() - claims.password_entered_at < 60);
    assert_eq!(claims.issued_at, claims.password_entered_at);
    assert_eq!(claims.expires_at, claims.password_entered_at + 7 * DAY);
    assert_eq!(
        response.json::<Value>().await.unwrap(),
        json!({"username": "someone"})
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn answers_401_to_a_wrong_username_or_password() {
    let server = TestServer::start(LONG_SILENCE).await;

    for (username, password) in [(USERNAME, "wrong"), ("nobody", PASSWORD)] {
        let request = start_request(sign_in(&server, username, password));

        assert_eq!(
            status_and_text(request).await,
            (
                StatusCode::UNAUTHORIZED,
                Error::WrongCredentials.to_string()
            ),
            "{username}"
        );
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn answers_422_to_credentials_in_the_wrong_format() {
    let server = TestServer::start(LONG_SILENCE).await;

    for body in [
        json!([USERNAME, PASSWORD]),
        json!({"username": "Someone", "password": PASSWORD}),
        json!({"username": USERNAME, "password": "a".repeat(31)}),
    ] {
        let request = sign_in(&server, USERNAME, PASSWORD).json(&body);

        let status = answer(request).await.status();

        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{body}");
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn answers_413_to_a_sign_in_above_16_kib() {
    let server = TestServer::start(LONG_SILENCE).await;

    let response = answer(sign_in(&server, USERNAME, &"a".repeat(16 * 1024))).await;

    assert_eq!(response.status(), StatusCode::PAYLOAD_TOO_LARGE);
}

#[tokio::test(flavor = "multi_thread")]
async fn answers_503_after_waiting_a_second_for_4_other_password_checks() {
    let server = TestServer::start(LONG_SILENCE).await;
    let _other_checks = server.password_checks.try_acquire_many(4).unwrap();
    let start = Instant::now();

    let request = start_request(sign_in(&server, USERNAME, PASSWORD));

    assert_eq!(
        status_and_text(request).await,
        (
            StatusCode::SERVICE_UNAVAILABLE,
            Error::TooManySignIns.to_string()
        )
    );
    let waited = start.elapsed();
    assert!((1..3).contains(&waited.as_secs()), "waited {waited:?}");
}

#[tokio::test(flavor = "multi_thread")]
async fn accepts_a_token_in_the_cookie_in_the_header_and_in_both() {
    let server = TestServer::start(LONG_SILENCE).await;
    let token = &*server.token;
    let of_another_sign_in = token_with(&server, |claims| claims.sign_in_id = Uuid::nil());

    for (cookie, authorization) in [
        (Some(token), None),
        (None, Some(bearer(token))),
        (Some(token), Some(bearer(&of_another_sign_in))),
    ] {
        let case = format!("cookie {cookie:?}, header {authorization:?}");
        let request = me(&server, cookie, authorization);

        assert_eq!(
            status_and_text(start_request(request)).await,
            (StatusCode::OK, r#"{"username":"someone"}"#.to_owned()),
            "{case}"
        );
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn answers_401_without_a_valid_token() {
    let server = TestServer::start(LONG_SILENCE).await;
    let valid = &*server.token;
    let expired = &*token_with(&server, |claims| {
        claims.expires_at = get_current_timestamp() - 1;
    });
    let other_key = SigningKey::new("another signing key, not the server's").unwrap();
    let forged = &*other_key.sign(&server.signing_key.verify(valid).unwrap());
    let other_user = &*server.add_user("another", "another-key").await;

    for (cookie, authorization, error) in [
        (None, None, Error::MissingToken),
        (Some(forged), None, Error::InvalidToken),
        (Some(valid), Some(bearer(expired)), Error::InvalidToken),
        (Some(expired), Some(bearer(valid)), Error::InvalidToken),
        (Some(valid), Some("Basic eDp5".into()), Error::InvalidToken),
        (
            Some(valid),
            Some(bearer(other_user)),
            Error::TokensOfTwoUsers,
        ),
    ] {
        let case = format!("cookie {cookie:?}, header {authorization:?}");
        let request = me(&server, cookie, authorization);

        assert_eq!(
            status_and_text(start_request(request)).await,
            (StatusCode::UNAUTHORIZED, error.to_string()),
            "{case}"
        );
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn replaces_a_token_that_is_more_than_a_day_old() {
    let server = TestServer::start(LONG_SILENCE).await;
    let now = get_current_timestamp();
    let token_issued_at = |issued_at| {
        token_with(&server, |claims| {
            claims.password_entered_at = now - 10 * DAY;
            claims.issued_at = issued_at;
            claims.expires_at = issued_at + 7 * DAY;
        })
    };
    let old = token_issued_at(now - DAY - 1);
    let fresh = token_issued_at(now - DAY + 600);

    let response = answer(me(&server, Some(&old), None)).await;
    let new = claims_in_cookie(&server, &response);
    let expected = Claims {
        issued_at: new.issued_at,
        expires_at: new.issued_at + 7 * DAY,
        ..server.signing_key.verify(&old).unwrap()
    };
    assert_eq!(new, expected);

    let response = answer(me(&server, Some(&fresh), None)).await;
    assert!(!response.headers().contains_key(SET_COOKIE));
}

#[tokio::test(flavor = "multi_thread")]
async fn renews_no_token_beyond_30_days_after_the_password() {
    let server = TestServer::start(LONG_SILENCE).await;
    let now = get_current_timestamp();
    let password_entered_at = now - 29 * DAY;
    let old = token_with(&server, |claims| {
        claims.password_entered_at = password_entered_at;
        claims.issued_at = now - 2 * DAY;
    });

    let response = answer(me(&server, None, Some(bearer(&old)))).await;

    let expires_at = claims_in_cookie(&server, &response).expires_at;
    assert_eq!(expires_at, password_entered_at + 30 * DAY);
}

#[tokio::test(flavor = "multi_thread")]
async fn refuses_only_changes_from_other_sites() {
    let server = TestServer::start(LONG_SILENCE).await;

    for (name, value, status) in [
        ("Sec-Fetch-Site", "cross-site", StatusCode::FORBIDDEN),
        ("Sec-Fetch-Site", "same-site", StatusCode::FORBIDDEN),
        ("Sec-Fetch-Site", "same-origin", StatusCode::OK),
        ("Sec-Fetch-Site", "none", StatusCode::OK),
        ("Origin", "https://example.com", StatusCode::FORBIDDEN),
    ] {
        let change = sign_in(&server, USERNAME, PASSWORD).header(name, value);

        let response = answer(change).await;

        assert_eq!(response.status(), status, "{name}: {value}");
        assert_eq!(response.headers()["Cache-Control"], "no-store");
    }

    let write = server.request(Method::PUT, "build-box/file?path=a");
    let response = answer(write.header("Sec-Fetch-Site", "cross-site")).await;
    assert_eq!(response.status(), StatusCode::FORBIDDEN);

    let read = me(&server, Some(&server.token), None).header("Sec-Fetch-Site", "cross-site");
    let response = answer(read).await;
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(response.headers()["Cache-Control"], "no-store");
}

#[tokio::test(flavor = "multi_thread")]
async fn opens_a_terminal_only_for_a_signed_in_user_on_a_page_of_the_app() {
    let server = TestServer::start(LONG_SILENCE).await;
    let _host = server.registered_host().await;
    let signed_in = ("Authorization", &*bearer(&server.token));
    let own_page = ("Origin", &*format!("http://{}", server.address));
    let other_port = ("Origin", &*format!("http://{}:1", server.address.ip()));

    for (headers, status) in [
        (&[signed_in, own_page][..], 101),
        (&[own_page], 401),
        (&[signed_in, other_port], 403),
        (&[signed_in, ("Origin", "null")], 403),
        (
            &[signed_in, own_page, ("Sec-Fetch-Site", "cross-site")],
            403,
        ),
    ] {
        let url = format!("ws://{}/api/hosts/build-box/terminals/a", server.address);
        let request = ClientRequestBuilder::new(url.parse().unwrap());
        let request = headers.iter().fold(request, |request, (name, value)| {
            request.with_header(*name, *value)
        });

        let answer = match connect_async(request).await {
            Ok((_, response)) => response.status(),
            Err(tungstenite::Error::Http(response)) => response.status(),
            Err(error) => panic!("{error}"),
        };

        assert_eq!(answer.as_u16(), status, "{headers:?}");
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn closes_a_terminals_websocket_when_the_sign_in_expires() {
    let mut server = TestServer::start(LONG_SILENCE).await;
    let _host = server.registered_host().await;
    let expires_at = get_current_timestamp() + 4;
    server.token = token_with(&server, |claims| claims.expires_at = expires_at);
    let mut terminal = server.open_terminal("build-box", "a").await;

    let end = receive(&mut terminal).await;

    assert!(matches!(end, None | Some(Err(_))), "got {end:?}");
    assert!(get_current_timestamp() >= expires_at, "closed too early");
}
