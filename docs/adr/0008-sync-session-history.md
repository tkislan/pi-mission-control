# 0008: Keep a copy of session history in the app's database

- Status: Superseded by [0027](0027-sync-sessions-by-last-entry-and-count.md)
- Date: 2026-12-13

## Context

The app is more than a remote control: session history syncs into its database by itself,
including whatever happened while the connection was down.

Pi stores a session as an append-only tree of entries with stable IDs, and
[documents](https://pi.dev/docs/latest/rpc-commands#get_entries) an entry ID as a durable
cursor. An extension reads the same entries through `ctx.sessionManager.getEntries()`.

## Decision

Pi's session is the original and the app's copy follows it:

1. On connecting, the extension announces its session.
2. The app calls for every entry after the last one it has stored.
3. While connected, the extension notifies the app of new entries. Each notification names the
   entry before it, so the app notices a gap and repeats step 2.

Entries are stored as Pi wrote them, keyed by session and entry ID, which makes receiving one
twice harmless. All branches are kept, not only the active one.

Pi's session ID doesn't identify a session by itself: `--session-id` lets people choose it, and it
is unique only within one project directory. A session is identified by its user, machine, project
directory, and Pi's ID together.

Token-by-token updates are sent for live viewing and not stored.

## Alternatives

- **The extension queues unsent events and replays them.** The queue is lost when Pi exits,
  unless it is written to disk, where Pi already keeps the same data.
- **Store the live event stream.** Any missed event leaves a permanent hole.

## Consequences

Nothing is lost while the app is unreachable, because Pi's session file still holds it. But a
session closed during that time catches up only when it is next opened, unless the extension
also uploads sessions that aren't open. A session started with `--no-session` exists only in
memory, so whatever wasn't synced before it closes is gone.

The database holds whole transcripts, including file contents, command output, and any secret
that appears in them. A leak of the database is as serious as a leak of those machines' files.

Pi's entry format can change between releases, so reading stored entries has to cope with
types and fields the app doesn't know.
