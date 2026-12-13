# 0018: Pass dependencies by hand

- Status: Accepted
- Date: 2026-12-13

## Context

Request handlers need the database, the settings, and the live connections to machines, and tests
have to be able to set these up.

## Decision

No dependency injection crate. `main` builds what the server needs, puts it in one struct, and axum
hands that struct to every handler as its state. Anything else gets what it needs as arguments.

A trait is added only once something has a second implementation. None does now: tests use a real
Postgres ([0020](0020-test-against-a-real-postgres.md)) and a real WebSocket, and code that depends on
the time takes it as an argument.

The UI side already has this: the client core asks for effects instead of performing them
([0011](0011-share-client-logic-in-a-rust-core.md)), and Dioxus passes shared values down through its
context.

## Alternatives

- **[`shaku`](https://crates.io/crates/shaku), the most used injection crate.** It wires traits to
  implementations, which helps once there are many of both. None of 14 well-known Rust projects
  checked on 2026-12-13, crates.io and Lemmy among them, uses it or any of eight similar crates.

## Consequences

A new dependency means one more field and one more line in `main`, and the compiler reports whatever
is missing.
