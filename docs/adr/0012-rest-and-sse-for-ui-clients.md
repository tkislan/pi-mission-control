# 0012: Serve UI clients over REST and server-sent events

- Status: Accepted, resuming by entry ID superseded by [0033](0033-route-sessions-to-the-host.md), the check of `Origin` by [0049](0049-sign-in-with-a-jwt.md), and using only REST and server-sent events by [0058](0058-open-terminals-from-the-web-ui.md)
- Date: 2026-12-13

## Context

The web UI and later native apps need to load sessions, send prompts and aborts, and follow a
session live. [0003](0003-websocket-transport.md) covers only the Pi extension.

## Decision

UI clients use REST for everything they ask for or change, and one server-sent event stream for
each session they follow.

Every stored entry is sent with its Pi entry ID as the event ID. After a lost connection the
client sends the last ID it saw and receives everything after it, the same cursor the extension
uses ([0008](0008-sync-session-history.md)).

## Alternatives

- **WebSocket with JSON-RPC, as for the extension.** Needed there because the server makes the
  calls. Here the client does, and session updates flow one way, so it would add reply matching
  and reconnection for nothing.

## Consequences

Text still being streamed has no entry ID yet. After a reconnect the server sends the current
message again from its start.

The browser sends the sign-in cookie with every request, so requests that change something must
be refused unless their `Origin` is the app's own.

Browsers open at most six connections to a host over HTTP/1.1, and each stream holds one, so
the app should be reached over HTTP/2.
