# 0014: Serve HTTP with axum

- Status: Accepted
- Date: 2026-12-13

## Context

The server offers a REST API and event streams to UI clients
([0012](0012-rest-and-sse-for-ui-clients.md)), accepts WebSockets from the Pi extension
([0003](0003-websocket-transport.md)), and serves the web UI's static files.

## Decision

[axum](https://github.com/tokio-rs/axum), used directly.

WebSockets and server-sent events with event IDs are built in, and the handshake can be refused
before it completes when the API key is wrong. It is by far the most used Rust web framework,
has the most contributors, and is what Dioxus's own server is built on.

## Alternatives

- **Dioxus's server functions.** They are axum endpoints that the UI calls like ordinary
  functions. The extension and native apps need a plain HTTP API, and the shared core makes the
  requests, not the UI ([0011](0011-share-client-logic-in-a-rust-core.md)).
- **[actix-web](https://github.com/actix/actix-web).** Mature, and ahead in some benchmarks, but
  Postgres and the network will limit this app long before the web framework does. Server-sent
  events aren't part of its main crate.
- **Rocket, Salvo, Poem.** Each depends mostly on one person, and Poem had no release in the past
  year.

## Consequences

axum is pre-1.0, so its minor releases can break code.

The sign-in cookie needs the UI and the API on the same origin. During development the UI comes
from `dx serve`, which has to proxy API requests to the server.
