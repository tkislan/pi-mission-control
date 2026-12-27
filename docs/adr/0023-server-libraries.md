# 0023: Use widely adopted libraries for the server's basics

- Status: Accepted, Argon2's default settings and `tower-http` for refusing other sites superseded by [0048](0048-sign-in-with-a-jwt.md)
- Date: 2026-12-13

## Context

Beyond axum ([0014](0014-serve-http-with-axum.md)) and Diesel
([0010](0010-query-postgres-with-diesel.md)), the server needs sign-in, API keys, dates, errors, and
logs.

## Decision

| For | Library |
|---|---|
| Passwords | `argon2` with its default settings, which are OWASP's minimum |
| Sign-in tokens | `jsonwebtoken`, version 12 or later |
| Cookies | `axum-extra` |
| Refusing requests from other sites, serving the web UI, request logs | `tower-http` |
| API keys | `getrandom` to make them, `sha2` to hash them |
| Database connections | `deadpool`, through `diesel-async` |
| Dates and times | `jiff` |
| IDs | `uuid`, version 7, made by Postgres |
| Errors | `thiserror` |
| Logs | `tracing`, `tracing-subscriber` |

Settings are read with the standard library.

## Alternatives

Compared on 2026-12-13 by security advisories, upkeep, and which library 14 well-known Rust projects
use, crates.io and Lemmy among them.

- **[`chrono`](https://github.com/chronotope/chrono/issues/1768) for dates.** Its maintainers deprecated
  it in 2026 and recommend `jiff`, which Diesel supports directly.
- **`jwt-simple` for tokens.** It has no known advisories, but one project uses it against eight for
  `jsonwebtoken`, and by default it accepts a token for 15 minutes after it expires.
- **`bb8` for connections.** Equally maintained. The two projects that use `diesel-async` both chose
  `deadpool`.
- **`tower-cookies`, `blake3`, `ulid`, `snafu`.** Each used by one to three of the projects, against 5
  to 12 for the library chosen.

## Consequences

`jsonwebtoken` before version 12
[accepted tokens signed with an empty key](https://github.com/Keats/jsonwebtoken/security/advisories/GHSA-698m-q5wh-jf73).
It accepts a token for one minute after it expires unless told otherwise.

Session content, API keys, and tokens never go into the logs.
