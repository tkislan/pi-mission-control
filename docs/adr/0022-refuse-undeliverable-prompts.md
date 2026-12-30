# 0022: Refuse a prompt that can't be delivered now

- Status: Accepted, the ID of the prompt that starts a session superseded by [0048](0048-start-and-read-sessions.md), and the IDs of all others by [0055](0055-send-prompts-to-existing-sessions.md)
- Date: 2026-12-13

## Context

A prompt runs commands on someone's machine. The machine may be offline when it is sent, and a
connection can drop after the prompt arrived but before the reply did.

## Decision

A prompt for a session that isn't connected is refused, and the person is told so. The server doesn't
keep it for later.

Every prompt carries an ID made by the client that sends it. The extension remembers the IDs it has
seen and answers a repeated one without running it again, so retrying is always safe. Steering messages
work the same way.

## Alternatives

- **Queue prompts until the machine returns.** It may return days later, when the prompt no longer fits
  what is in the directory.
- **Never retry.** After a dropped connection, the person would have to work out from the transcript
  whether the prompt arrived.

## Consequences

The extension has to keep the IDs for as long as a client might retry.
