# 0004: Pair the extension and the app with an API key

- Status: Accepted, storing only a hash superseded by [0038](0038-api-keys-for-the-first-version.md)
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

The app generates each key at random, stores only its hash, and shows the key once, when it is
created. A plain SHA-256 hash is enough, because a random key can't be guessed the way a
password can, and it lets the app find a key by its hash.

Users create, list, and delete their keys in the web UI. Each key has a name, which is
required, since nothing else tells keys apart once they have been shown. The list shows when
each key was created and last used.

There are no scopes: every key can do everything the extension needs.

## Alternatives

- **A pairing code exchanged for a per-device credential.** Nothing long-lived to copy by
  hand, but needs an exchange flow and credential storage on both sides.
- **Mutual TLS.** Stronger, but the user would have to manage certificates.

## Consequences

Whoever holds the key can pair, so any connection that leaves the machine must use `wss://`.

Deleting a key closes the connections opened with it at once. The sessions it synced stay, so a
session records which user it belongs to, not which key.

A connection can stay open for weeks, so the last use is updated about once a minute while one
is open, not only when it starts.

A key shared by several machines doesn't say which one is connecting, so the extension has to
identify its machine in the protocol. Revoking a shared key disconnects all of them.

The built-in WebSocket client accepts request headers in every runtime the extension meets: Node
22.19, the oldest that Pi supports, Node 26.15, and Bun 1.4, which Pi's standalone binaries use.
