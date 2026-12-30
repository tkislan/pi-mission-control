# 0032: Run Pi sessions headless in a host program on each machine

- Status: Accepted, keeping sessions started in a terminal out of reach partly superseded by [0048](0048-start-and-read-sessions.md) and [0055](0055-send-prompts-to-existing-sessions.md)
- Date: 2026-12-21

## Context

[0002](0002-attach-through-a-pi-extension.md) attached to Pi through an extension so that the app could reach a
session already open in a terminal. That isn't needed: machines are meant to be headless workspaces, with every
session started and controlled from the app. An extension can't start a session where Pi isn't running, and it can do
less than a program that starts Pi: it can't run `!` commands, change Pi's queue, or turn automatic retries off
([what an extension can and can't do](../kb/pi-extension-reach.md)).

## Decision

Each machine runs a host program. It opens the connection to the app
([0003](0003-websocket-transport.md)), and starts, runs, and stops Pi sessions when the app asks. Sessions run only
in the host. The app doesn't reach sessions started in a terminal.

## Alternatives

- **Keep the extension, and add a host that only starts Pi.** It also reaches sessions started in a terminal, which
  aren't needed, at the price of two programs on each machine and the extension's limits.

## Consequences

Where earlier decisions say "the extension", the host takes its place. The API key no longer passes through Pi's
environment. How the host answers Pi's questions ([0026](0026-answer-pis-questions-from-the-web-ui.md)) changes with
how it runs Pi, and so does the language of the protocol types it uses
([0006](0006-protocol-types-from-json-schema.md)).

The host is [dev-host](https://github.com/tkislan/dev-host).
[pi-remote-control](https://github.com/tkislan/pi-remote-control) was written for the extension.
