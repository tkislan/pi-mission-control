# 0033: Route sessions to their host instead of storing them

- Status: Accepted, what Postgres keeps partly superseded by [0039](0039-identify-hosts-by-name.md) and [0048](0048-sign-in-with-a-jwt.md)
- Date: 2026-12-21

## Context

Since [0032](0032-run-sessions-in-a-host-program.md), every Pi session runs in a host program, and its session
file there is complete. A copy in the app's database ([0027](0027-sync-sessions-by-last-entry-and-count.md),
[0028](0028-store-sessions-in-two-tables.md)) needs a catch-up protocol, tables that follow Pi's entry format,
which changes between Pi versions, and server memory for answers still being written
([0030](0030-continue-streamed-answers-after-a-reconnect.md)). The first version should be as small as it can be.

## Decision

The app keeps no copy of sessions. It passes each request to the host that runs the session, and the host's
events to the browsers following it.

- While a host is disconnected, its sessions show as disconnected, and every request for them fails at once.
  Nothing is queued, as [0022](0022-refuse-undeliverable-prompts.md) already does for prompts.
- When a host's connection drops, the app ends its browsers' event streams with a disconnected event and fails
  the calls still waiting.
- The host turns Pi's entries into the protocol's types ([0006](0006-protocol-types-from-json-schema.md)). The app
  and the web UI don't read Pi's format.
- Entries are read in the order Pi stored them, after a given entry and up to a limit. Images go by URL through
  the app, not inside the entries.
- A browser that opens a session, or reconnects, subscribes to its events first and then asks for a snapshot: the
  entries, the answer being written, open dialogs, the session's status, and a sequence number. The host numbers
  each session's live events, and the browser drops those at or below the snapshot's number.
- Subagents are found as [0031](0031-sync-subagent-sessions-from-their-files.md) describes, and read like any
  other session.

Postgres keeps users, sign-ins, and API keys.

## Alternatives

- **Keep a copy in Postgres** ([0027](0027-sync-sessions-by-last-entry-and-count.md),
  [0028](0028-store-sessions-in-two-tables.md)). History and search while a host is offline, for the catch-up
  protocol, the tables, and following Pi's format in Rust.

## Consequences

This supersedes [0017](0017-keep-every-session-the-extension-sends.md), 0027, and 0028. It also replaces:

- resuming a browser's stream by the last entry ID ([0012](0012-rest-and-sse-for-ui-clients.md)),
- the server's memory of unfinished answers and the answers joined partway (0030); live IDs still link an
  answer to its entry,
- syncing subagent sessions and the `parent_id` column (0031).

A host that is offline has nothing to show: no history and no session list. Searching history needs either the
host to search its own files or a copy added later. A copy can be built from the same reads, entries after a
given one, without changing the host.

Session transcripts, with the prompts, file contents, command output, and credentials in them, stay on the
machine that ran them.
