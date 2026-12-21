# 0027: Sync sessions by last entry and entry count

- Status: Superseded by [0033](0033-route-sessions-to-the-host.md)
- Date: 2026-12-14
- Replaces: [0008](0008-sync-session-history.md)

## Context

[0008](0008-sync-session-history.md) keeps a copy of Pi's sessions in the app's database. Two of its
rules failed when tried against [Pi with a fake model](https://github.com/tkislan/dev-host/blob/main/docs/kb/pi-with-a-fake-model.md):

- It identified a session by user, machine, project directory, and Pi's session ID. With an ID chosen
  through `--session-id`, a session that was deleted and started again, and every run with
  `--no-session`, counted as the same one. Renaming a machine would have made all its sessions new.
- It asked for every entry after the last one stored. Two Pi processes can have one session open, and
  both write to its file. If one of them wasn't connected, its entries can sit before the last one stored
  and would never be asked for.

## Decision

Pi's session is the original and the app's copy follows it.

A session is identified by its user, Pi's session ID, and the start time in Pi's session header. Machine
and directory are only shown.

1. On connecting, the extension announces its session.
2. The app calls for entries, naming the last one it has stored and how many it has in total. If that
   entry is at that position in Pi's list, the extension returns what follows. Otherwise it returns
   everything.
3. While connected, the extension notifies the app of new entries. Each notification names the
   entry before it, so the app notices a gap and repeats step 2.

Entries are stored as Pi wrote them, and one that is already stored is skipped. All branches are kept, not
only the active one. Token-by-token updates are sent for live viewing and not stored.

The current position in the tree isn't stored either. The extension reports it while connected, and Pi
itself forgets it: a reopened session continues from its last entry.

## Alternatives

- **Pi's session ID alone.** Unique only while nobody chooses one.
- **The extension queues unsent events and replays them.** The queue is lost when Pi exits,
  unless it is written to disk, where Pi already keeps the same data.
- **Store the live event stream.** Any missed event leaves a permanent hole.

## Consequences

Nothing is lost while the app is unreachable, because Pi's session file still holds it. But a
session closed during that time catches up only when it is next opened, unless the extension
also uploads sessions that aren't open. A session started with `--no-session` exists only in
memory, so whatever wasn't synced before it closes is gone.

While two processes have a session open, each one's count differs from the app's, so each sends the whole
session again whenever it reconnects.

A session file copied to another machine is the same session there, and shows the machine that connected
last.

The database holds whole transcripts, including file contents, command output, and any secret
that appears in them. A leak of the database is as serious as a leak of those machines' files.

Pi's entry format can change between releases, so reading stored entries has to cope with
types and fields the app doesn't know.
