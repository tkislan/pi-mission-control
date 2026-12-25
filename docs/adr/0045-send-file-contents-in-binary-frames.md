# 0045: Send file contents in binary frames, announced by a JSON-RPC message

- Status: Accepted
- Date: 2026-12-25

## Context

The server calls a host to read and write files ([0007](0007-json-rpc-over-the-websocket.md)). A file holds any bytes,
but every message is JSON ([0006](0006-protocol-types-from-json-schema.md)). These calls share one WebSocket connection
with every other message between the server and the host ([0003](0003-websocket-transport.md)), and a file in transfer
mustn't hold those up.

## Decision

File contents travel in binary WebSocket frames, not in the JSON. The rules are the same in both directions:

- A message with a `contentSize` is followed by exactly that many bytes, in binary frames. A `writeFile` call has one,
  and so does the answer to `readFile`.
- Each frame starts with the call's `id` as 4 bytes, big-endian, followed by at most 64 KiB of content, so a frame is at
  most 65,540 bytes.
- An empty file has no frames.
- Frames of different calls, and any other message, can come between the frames of one file.
- A frame for an unknown `id` is ignored.

A file is at most 5 MiB. A call fails when no message of it is sent or received for as long as the silence limit, 60
seconds ([0039](0039-identify-hosts-by-name.md)), however long the whole transfer takes.

The server still makes every call (0007). A request for a host that isn't connected still fails at once, and nothing is
queued ([0033](0033-route-sessions-to-the-host.md)).

## Alternatives

- **Base64 inside the JSON.** Every message would stay JSON, but the content would be a third larger.
- **One binary frame for each file.** No pieces to put together, but it holds up every other message on the connection
  for as long as it takes.

## Consequences

This supersedes the part of 0006 that makes every message JSON.

The content is in no schema, so `schemars` doesn't describe it and `typebox` doesn't check it (0006). Each side follows
the rules above in its own code.

The receiver keeps the pieces in memory until the file is complete, so a half-received file is never written. A transfer
can't be resumed, and a file can't be read in part.

A host carries out one file operation at a time, so two writes from the app can't leave a mix of both, and a read can't
return part of one. That covers only the work on the disk: files can still be in transfer at the same time. Nothing
detects that a file changed since it was read, so the last write wins.

A call can wait behind a slow operation on its host, such as deleting a large directory. It then fails after the silence
limit, and the host may still carry it out afterwards.

A file in transfer still delays other messages by what the sender's system has already buffered, because a piece counts
as sent once it is in that buffer. On a slow link that was several seconds ([what was measured](../kb/axum.md)).

A slow upload can end its host's connection although it keeps moving. The host sends nothing while it receives a file,
and a ping waits behind the pieces that are already buffered. When the host needs longer than the silence limit to read
them, the server takes it for gone, and every call on that connection fails. Through a proxy that buffered the file,
5 MiB at 64 KiB a second failed that way; with small buffers on the proxy it arrived.
