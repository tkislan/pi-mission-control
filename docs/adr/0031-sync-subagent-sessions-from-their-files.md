# 0031: Sync subagent sessions from their files

- Status: Accepted, syncing superseded by [0033](0033-route-sessions-to-the-host.md)
- Date: 2026-12-15

## Context

Pi has no subagents of its own; extensions add them ([how subagents reach the app](https://github.com/tkislan/dev-host/blob/main/docs/kb/pi-subagents.md)). The
two most used ones save each subagent as a Pi session file whose header names the parent's file in
`parentSession`, in a folder beside the parent's file. The parent session holds only a record of the run.
[pi-remote-control](https://github.com/tkislan/pi-remote-control) keeps subagents from connecting, so none of
this reaches the app.

The web UI should show the subagents of a session, including the ones still running and what they are doing.

## Decision

The parent's extension syncs its subagents' sessions over its own connection, the same way as its own session
([0027](0027-sync-sessions-by-last-entry-and-count.md)), and names the parent with each of them.

A subagent's session is a file anywhere in the folder beside the parent's file that is named after that file or
after the parent's session ID, whose header names the parent's file, or the file of one of its subagents, in
`parentSession`. The extension looks for them when the parent session starts, and watches for new files and new
entries while it is open. Pi adds each entry to the file as soon as it exists, so a subagent's task, each tool
call, and each answer arrive as they happen.

`sessions` gets one more column:

```sql
alter table sessions add column parent_id uuid references sessions (id) on delete cascade;
```

The web UI lists subagents under their parent, not among the person's own sessions. A subagent counts as working
while its last entry waits for an answer: its task, a tool call, or a tool result. Subagents are shown, not
controlled. Prompts go to the parent session.

## Alternatives

- **Each subagent connects through the copy of the extension that runs in it.** It would stream text piece by
  piece, but needs the API key in subagent processes, which pi-remote-control removes on purpose, and
  `pi-subagents` doesn't load extensions into subagents that run in the parent's process.
- **Read each extension's records and events.** They differ between extensions and don't hold the transcript.
- **Support one subagent extension through its API.** Ties the app to one package that releases every few days.

## Consequences

Any extension that saves subagents the same way is covered. Pi's own example keeps the transcript in the parent's
tool result, which is synced anyway. Subagents kept only in memory, and files moved elsewhere through an
extension's settings, aren't found.

Forks and clones also name a parent in `parentSession`, but sit beside it rather than in its folder, so they
aren't taken for subagents.

A subagent's text appears when a message is finished, not while it is written. A subagent that outlives the
parent's Pi process catches up the next time the parent session is opened, and one whose process died looks as
if it is still working.

How both extensions store subagents was read in their source, not run. The extension's tests should run them.
