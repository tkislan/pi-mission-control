# 0020: Test against a real Postgres, in GitHub Actions

- Status: Accepted
- Date: 2026-12-13

## Context

Most of the server's behavior is in its queries and its connections, and that is also where
substitutes differ most from the real thing.

## Decision

Server tests start the real server on a free port and talk to it over HTTP and WebSocket. One side of
the WebSocket is a fake extension written for the tests.

They use a real Postgres. Each test creates its own database, so tests run in parallel and leave
nothing behind for each other. Docker Compose provides Postgres on a developer's machine, and a service
container does in CI.

Rules shared by every UI are tested in the client core, which needs neither a browser nor a server.

GitHub Actions runs the checks from `AGENTS.md` and builds the web UI on every pull request.

## Alternatives

- **An in-memory stand-in for the database.** Faster, but it wouldn't have caught `jsonb` rejecting
  `\u0000` ([0009](0009-store-data-in-postgres.md)), and needs a trait around every query.
- **One transaction per test, rolled back at the end.** Faster than a database each, but the server
  uses several connections at once and they can't share a transaction.
- **[`testcontainers`](https://crates.io/crates/testcontainers).** Starts Postgres from the test itself,
  for one more dependency and a slower start.

## Consequences

Running the server's tests needs a running Postgres.
