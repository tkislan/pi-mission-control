# 0030: Link streamed answers to their entries with live IDs, and continue them after a reconnect

- Status: Accepted, the server's memory of unfinished answers superseded by [0033](0033-route-sessions-to-the-host.md)
- Date: 2026-12-15
- Replaces: [0029](0029-link-streamed-answers-by-live-id.md)

## Context

Pi streams an answer and the output of running tools in pieces, and stores one entry when they are finished
([how Pi's sessions behave](../kb/pi-sessions.md)). The pieces carry no entry ID. A browser shows the pieces
as they arrive and replaces them with the stored entry, so it has to know which pieces an entry replaces.
[0027](0027-sync-sessions-by-last-entry-and-count.md) already keeps the pieces out of the database.

[0029](0029-link-streamed-answers-by-live-id.md) had the extension send the whole answer so far again after
reconnecting. The answer is replaced by its entry a moment later anyway, so the missing start isn't worth it.

## Decision

The extension gives every answer a random live ID when it starts, and sends it with each piece. When Pi has
stored the answer, the extension sends the entry together with that live ID. The entry is the first assistant
entry added after `message_end`, and the extension's tests check that it is the one `turn_end` names in
`messageEntryId`. The output of a running tool is identified by its tool call ID, which the stored result
carries too.

The server keeps unfinished answers and tool output in memory, for each connected Pi process, and passes them
on to browsers. An entry that names a live ID replaces that answer, and later pieces with that ID are ignored.
Whatever is still unfinished is dropped when Pi reports the run as over or the connection closes.

After reconnecting, the extension sends only new pieces. A piece whose live ID the server hasn't seen starts
a live answer marked as joined partway, and the web UI shows that its start is missing until the entry
replaces it.

## Alternatives

- **Send the whole answer so far after reconnecting**, as [0029](0029-link-streamed-answers-by-live-id.md) did.
  More for the extension to do, for text that is shown only until the entry arrives.
- **Match by order.** The next assistant entry from the same connection would replace the live answer. Every
  part on the way would have to keep the order, and a mistake shows an answer twice or removes the wrong one.
- **Match by a field of the message.** Its `timestamp` changed when an answer was aborted, `responseId` is
  optional, and the object Pi stores isn't the one the extension saw when an extension loaded earlier
  replaced it.
- **Wait for `turn_end`.** Pi's own link, but it comes only after the answer's tools have finished, so the
  answer would show twice while they run.
- **Store the pieces and delete them when the entry arrives.** A database write every few words, and leftovers
  whenever Pi stops in the middle of an answer, since Pi stores nothing of it then.

## Consequences

Stored history is never put together from pieces. A wrong link, or a gap after a reconnect, affects only what
is shown until the entry arrives. A restart of the server leaves the same gap.

Tool output has no gap: each update from the bash tool and from Pi's subagent example held the whole output so
far.

The link relies on Pi storing an answer right after `message_end`, which a release of Pi could change. The
extension's test notices that when the pinned version is raised.

The state lives in one server process, as [0019](0019-ship-one-container.md) runs only one.
