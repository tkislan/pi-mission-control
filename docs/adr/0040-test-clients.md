# 0040: Test the server with reqwest and tokio-tungstenite

- Status: Accepted
- Date: 2026-12-22

## Context

The server's tests start the real server and talk to it over HTTP and WebSocket
([0020](0020-test-against-a-real-postgres.md)). Rust's standard library has a client for neither.

## Decision

`reqwest` makes the HTTP requests, and `tokio-tungstenite` plays the host. Both are development dependencies only, so
the server's binary contains neither.

`futures-util` is a development dependency too: a `tokio-tungstenite` socket is read and written only through its
traits.

## Alternatives

- **Calling the router without a network**, as axum's own examples do with `tower`. It can't switch a request to a
  WebSocket, which most of these tests need.

## Consequences

axum 0.8.9 brings `tokio-tungstenite` 0.29 and the tests use 0.30, so a test build compiles both.
