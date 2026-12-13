# 0003: Connect the app and the extension over WebSocket

- Status: Accepted
- Date: 2026-12-13

## Context

Session events stream from the extension to the app while prompts and aborts arrive from
the app at any moment, so both sides need to send without being asked.

## Decision

The app and the extension exchange messages over one WebSocket connection. The app listens
and the extension connects out to it, so a machine running Pi needs no open port.

## Alternatives

- **Server-sent events plus HTTP POST.** Two channels to correlate and keep alive for what
  one WebSocket does.
- **gRPC streaming.** Typed on both sides, but adds a dependency and code generation to the
  extension.
- **Raw TCP.** Needs its own framing and is blocked by many proxies.

## Consequences

The extension needs no WebSocket library: Pi 1.10.0 requires Node 22.19 or later, which has
a built-in client. The Rust standard library has none, so the app will need a crate.

WebSocket doesn't reconnect or replay. The protocol has to define how a side that drops
catches up on what it missed.
