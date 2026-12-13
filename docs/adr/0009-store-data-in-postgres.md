# 0009: Store data in Postgres

- Status: Accepted
- Date: 2026-12-13

## Context

The app stores users, API keys, and the session history of every paired machine
([0008](0008-sync-session-history.md)).

## Decision

Everything goes in one Postgres database.

Pi's entries go in a `json` column, not `jsonb`. `jsonb` rejects any text containing `\u0000`,
which command output can contain, and reorders keys. `json` keeps an entry exactly as it
arrived.

## Alternatives

- **SQLite.** Nothing to install or run next to the app, but one writer at a time while many
  sessions stream in.

## Consequences

Running the app requires a Postgres server, version 18 or later: it creates the app's IDs with
`uuidv7()`, which older versions don't have.

One `\u0000` anywhere in an entry makes Postgres fail when it reads any field out of it, so
queries shouldn't look inside entries. Anything the app searches or sorts by, such as type,
parent, and time, gets its own column.
