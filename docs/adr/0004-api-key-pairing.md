# 0004: Pair the extension and the app with an API key

- Status: Accepted
- Date: 2026-12-13

## Context

Only an app and an extension that the user has paired may talk to each other.

## Decision

Pairing is an API key: an opaque string that the app creates and the user configures in the
extension. The extension sends it in the `Authorization` header of the WebSocket handshake,
so an unpaired connection is refused before any message is exchanged.

The key never goes in the URL, where servers and proxies log it.

An API key belongs to a user, and a user can have several. One key for all of a user's
machines is enough to start with; one per machine needs no change to the data model.

The app stores only a hash of each key and shows the key once, when it is created.

## Alternatives

- **A pairing code exchanged for a per-device credential.** Nothing long-lived to copy by
  hand, but needs an exchange flow and credential storage on both sides.
- **Mutual TLS.** Stronger, but the user would have to manage certificates.

## Consequences

Whoever holds the key can pair, so any connection that leaves the machine must use `wss://`.

A key shared by several machines doesn't say which one is connecting, so the extension has to
identify its machine in the protocol. Revoking a shared key disconnects all of them.

Node's built-in WebSocket accepts request headers (checked on Node 26.15).
