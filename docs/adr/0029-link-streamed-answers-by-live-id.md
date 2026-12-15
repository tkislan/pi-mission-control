# 0029: Link streamed answers to their entries with live IDs, and keep them in memory only

- Status: Superseded by [0030](0030-continue-streamed-answers-after-a-reconnect.md)
- Date: 2026-12-15

## Context

Pi streams an answer and the output of running tools in pieces, and stores one entry when they are finished
([how Pi's sessions behave](../kb/pi-sessions.md)). The pieces carry no entry ID. A browser shows the pieces
as they arrive and replaces them with the stored entry, so it has to know which pieces an entry replaces.
[0027](0027-sync-sessions-by-last-entry-and-count.md) already keeps the pieces out of the database.

## Decision

The extension gives every answer a random live ID when it starts, and sends it with each piece. When Pi has
stored the answer, the extension sends the entry together with that live ID. The entry is the first assistant
entry added after `message_end`, and the extension's tests check that it is the one `turn_end` names in
`messageEntryId`. The output of a running tool is identified by its tool call ID, which the stored result
carries too.

The server keeps unfinished answers and tool output in memory, for each connected Pi process, and passes them
on to browsers. An entry that names a live ID replaces that answer, and later pieces with that ID are ignored.
Whatever is still unfinished is dropped when Pi reports the run as over or the connection closes.

After reconnecting, the extension sends the whole answer or output so far once, then new pieces again. Pi gives
the extension the whole message with every piece.

## Alternatives

- **Match by order.** The next assistant entry from the same connection would replace the live answer. Every
  part on the way would have to keep the order, and a mistake shows an answer twice or removes the wrong one.
- **Match by a field of the message.** Its `timestamp` changed when an answer was aborted, `responseId` is
  optional, and the object Pi stores isn't the one the extension saw when an extension loaded earlier
  replaced it.
- **Wait for `turn_end`.** Pi's own link, but it comes only after the answer's tools have finished, so the
  answer would show twice while they run.
- **Store the pieces and delete them when the entry arrives.** A database write every few words, and leftovers
  whenever Pi stops in the middle of an answer, since Pi stores nothing of it then. The only gain, surviving a
  restart of the server, comes from the extension sending everything again after reconnecting.

## Consequences

Stored history is never put together from pieces. A wrong link affects only what is shown until the entry
arrives.

The link relies on Pi storing an answer right after `message_end`, which a release of Pi could change. The
extension's test notices that when the pinned version is raised.

The state lives in one server process, as [0019](0019-ship-one-container.md) runs only one.

[pi-remote-control](https://github.com/tkislan/pi-remote-control)'s decision 0008 says streamed output isn't
sent again after a reconnect, and has to change.
