# 0002: Attach to Pi through an extension

- Status: Superseded by [0032](0032-run-sessions-in-a-host-program.md)
- Date: 2026-12-13

## Context

The app must follow and steer Pi sessions, including one the user already has open in a
terminal.

## Decision

The Pi side is a TypeScript extension, kept in its own repository:
[pi-remote-control](https://github.com/tkislan/pi-remote-control). It runs inside the Pi
session, forwards events to the app, and passes prompts, steering messages, and aborts back
to Pi. This repository holds only the Rust app.

## Alternatives

- **Drive `pi --mode rpc` as a child process.** Keeps everything in Rust, but reaches only
  sessions the app started, never one open in the user's terminal.

## Consequences

The protocol between the app and the extension spans two repositories that are released
separately, so each side will meet older and newer versions of the other.
