# 0017: Keep every session the extension sends

- Status: Superseded by [0033](0033-route-sessions-to-the-host.md)
- Date: 2026-12-13

## Context

[0008](0008-sync-session-history.md) syncs session history but leaves open whether sessions that
ended before the app saw them are included, and how long history is kept.

## Decision

The extension decides which sessions it offers: open ones, closed ones, and ones from before it
was installed. The server takes whatever is offered and has no rules of its own about it.

The intent is that the extension offers all of them.

Nothing is deleted. Cleanup comes later.

## Alternatives

- **The server chooses what to sync.** It would need to know about sessions and settings that
  exist only on the machine running Pi.

## Consequences

The protocol can't assume that an offered session is open, or that a machine offers only one.

A machine can have hundreds of old sessions. Offering each one with the ID of its last entry
lets the server ask only for those it is missing.

The first sync uploads everything those sessions ever contained, including secrets that
appeared in them. That choice belongs in the extension, where the user can see it.

The database only grows.
