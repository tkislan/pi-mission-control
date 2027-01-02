# 0045: Send file contents as base64 in the JSON

- Status: Accepted, the last write winning in any case superseded by [0062](0062-name-the-content-that-a-write-replaces.md)
- Date: 2026-12-25

## Context

The server calls a host to read and write files ([0007](0007-json-rpc-over-the-websocket.md)). A file holds any bytes,
but every message is JSON ([0006](0006-protocol-types-from-json-schema.md)). These calls share one WebSocket connection
with every other message between the server and the host ([0003](0003-websocket-transport.md)).

Streaming the contents in small pieces beside the JSON was built first. It worked, but the user found it too complicated
for now and chose to send each file whole, in a single message.

## Decision

A file's whole content travels inside the JSON, as base64: the standard alphabet of
[RFC 4648, section 4](https://www.rfc-editor.org/rfc/rfc4648#section-4), padded. A `writeFile` call has it in
`params.content`, and the answer to `readFile` in `result.content`.

A file is at most 2 MiB, 2,097,152 bytes, on both sides, which makes a message of about 2.8 MB. The limit applies to the
decoded content, because the base64 texts of 2 MiB and of one byte more have the same length.

A call is one message to the host and one answer back. It fails with 504 when it isn't answered within the silence
limit, 60 seconds ([0039](0039-identify-hosts-by-name.md)), counted from when it is made. Waiting for its turn and being
sent count.

The server uses the `base64` crate, which other dependencies had already brought into `Cargo.lock`. The host uses Node's
`Buffer`.

The server still makes every call (0007). A request for a host that isn't connected still fails at once, and nothing is
queued ([0033](0033-route-sessions-to-the-host.md)).

## Alternatives

- **Pieces in binary frames, with confirmations.** Built first, and removed. Each frame held the call's `id` and at most
  64 KiB of content. The receiver confirmed every piece with a `received` notification, and the sender kept at most 4
  pieces unconfirmed. A listing during a transfer at 512 KiB a second was answered within 0.5 seconds, and an upload of
  5 MiB at 64 KiB a second arrived ([what was measured](../kb/axum.md)). It took about 150 lines of production code on
  each side, a second kind of message, state for each call on both sides, and timers on the host for content that
  stopped arriving.
- **One binary frame beside the JSON.** The content wouldn't grow, and the server would need no new dependency. But the
  content would be a second message, so each side would still have to match a frame to its call.

## Consequences

Every message stays JSON, as 0006 decided. The schemas say only that the content is a string, so each side checks its
size in its own code, and the server also checks that it is valid base64.

The content is a third larger on the connection than in the file.

A whole file is on the connection at once, so other messages in the same direction wait until it is through. At 512 KiB
a second, a file of 2 MiB took 5.5 seconds, and a listing requested 1 second into the transfer was answered about when
it ended ([what was measured](../kb/axum.md)).

Pings and their answers wait too. On a link slower than about 46 KiB a second (calculated), a file of 2 MiB takes longer
than the silence limit. The call then fails, and the server ends the connection and lists the host as offline until it
reconnects. An upload at 32 KiB a second failed that way, and one at 64 KiB a second arrived after 43.1 seconds. For the
connection, the limit counts from the host's last message, so a transfer can have less than the full 60 seconds.

The server reads nothing while it sends, so it reads the answer to one file only when the next one is through. Files
sent to a host at the same time therefore share the limits. Two uploads of 2 MiB at once need about 91 KiB a second
(calculated). On a slower link the server ends the connection and answers 503 for both, although the host has written
the first. With more at once, a write can be answered 504 after the host has carried it out
([what was measured](../kb/axum.md)).

A file above 2 MiB can't be transferred at all. A transfer can't be resumed, and a file can't be read in part. A file
arrives whole or not at all, so a half-received file is never written.

A host carries out one file operation at a time, so two writes from the app can't leave a mix of both, and a read can't
return part of one. Nothing detects that a file changed since it was read, so the last write wins.

A call can wait behind a slow operation on its host, such as deleting a large directory. It then fails after the silence
limit, and the host may still carry it out afterwards.
