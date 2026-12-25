# 0045: Send file contents in binary frames, announced and confirmed by JSON-RPC messages

- Status: Accepted
- Date: 2026-12-25

## Context

The server calls a host to read and write files ([0007](0007-json-rpc-over-the-websocket.md)). A file holds any bytes,
but every message is JSON ([0006](0006-protocol-types-from-json-schema.md)). These calls share one WebSocket connection
with every other message between the server and the host ([0003](0003-websocket-transport.md)), and a file in transfer
mustn't hold those up.

A sender can't tell by itself how much of a file has arrived. A `send` that returns has only filled a buffer, and every
later message, pings included, waits behind what is in it ([what was measured](../kb/axum.md)).

## Decision

File contents travel in binary WebSocket frames, not in the JSON. The rules are the same in both directions:

- A message with a `contentSize` is followed by exactly that many bytes, in binary frames. A `writeFile` call has one,
  and so does the answer to `readFile`.
- Each frame carries one piece: the call's `id` as 4 bytes, big-endian, followed by at most 64 KiB of content, so a
  frame is at most 65,540 bytes.
- An empty file has no frames.
- Frames of different calls, and any other message, can come between the frames of one file.
- A frame for an unknown `id` is ignored, and not confirmed.
- The receiver confirms every piece it accepts, also the last one, with a `received` notification. It holds the call's
  `id` and the `receivedSize`: all content of that call received so far, in bytes.
- The sender keeps at most 4 pieces, 262,144 bytes, of each call's content unconfirmed. This window is the sender's own
  constant, and nothing is negotiated.
- A confirmation for an unknown or finished call is ignored. One never lowers the confirmed size, and never fails a
  call.

A file is at most 5 MiB. The server fails a call when no message of it is sent or received for as long as the silence
limit, 60 seconds ([0039](0039-identify-hosts-by-name.md)), however long the whole transfer takes. A confirmation is a
message of its call. Like any message from the host, it also shows that the host is still there.

The host gives up on a transfer after the same 60 seconds:

- When the next piece of a `writeFile` call doesn't arrive, it drops the content and answers with the failure reason
  `other`, so that the server fails the call at once if it still waits.
- When the next confirmation of a `readFile` answer doesn't arrive, it drops the rest without a message, because the
  server has given up on that call.

The server still makes every call (0007). A request for a host that isn't connected still fails at once, and nothing is
queued ([0033](0033-route-sessions-to-the-host.md)).

## Alternatives

- **Base64 inside the JSON.** Every message would stay JSON, but the content would be a third larger.
- **One binary frame for each file.** No pieces to put together, but it holds up every other message on the connection
  for as long as it takes.
- **Only one unconfirmed piece.** The same code with another constant, but one round trip for each piece. With round
  trips of 100 ms, 5 MiB would take about 8 seconds instead of about 2 (calculated, not measured).
- **Confirmations without a window.** They would keep the host online during a slow upload, but other calls would still
  wait behind a whole file.
- **A priority queue for the connection.** It can only reorder what the program still holds, and the server's queue
  already holds only one message.
- **Count what the server sends as a sign that the host is still there.** A frozen host would stay online while calls to
  it keep coming.
- **A `cancel` message from the server, instead of the host's own limit.** One more message in the protocol, worth it
  once something else needs cancelling too.

## Consequences

This supersedes the part of 0006 that makes every message JSON.

The messages that announce and confirm content are in the schemas. The content itself isn't, so `schemars` doesn't
describe it and `typebox` doesn't check it (0006). Each side follows the rules above in its own code.

The receiver keeps the pieces in memory until the file is complete, so a half-received file is never written. A transfer
can't be resumed, and a file can't be read in part.

A host carries out one file operation at a time, so two writes from the app can't leave a mix of both, and a read can't
return part of one. That covers only the work on the disk: files can still be in transfer at the same time. Nothing
detects that a file changed since it was read, so the last write wins.

A call can wait behind a slow operation on its host, such as deleting a large directory. It then fails after the silence
limit, and the host may still carry it out afterwards.

Another message waits behind at most 256 KiB of each file in transfer, however much the system buffers. An upload that
keeps moving doesn't end its host's connection, because the host confirms each piece.

A transfer moves at most 256 KiB for each round trip between the server and the host, so 5 MiB takes about 20 round
trips, also on a fast connection.
