# 0007: Use JSON-RPC 2.0 over the WebSocket, with the app as the only caller

- Status: Accepted, telling a call from a notification by its `id` superseded by [0059](0059-tag-calls-and-notifications.md)
- Date: 2026-12-13

## Context

The app sends prompts and aborts and needs to know whether they worked, so replies have to be
matched to calls. Session events flow the other way and need no reply.

The app accepts the connection but makes the calls. Most libraries assume the opposite.

## Decision

Messages follow [JSON-RPC 2.0](https://www.jsonrpc.org/specification). Parameters and results
are the types from [0006](0006-protocol-types-from-json-schema.md).

Only the app makes calls. The extension answers them and sends notifications. When the
extension needs something from the app, it sends a notification and the app follows up with a
call. A question for the user works the same way: the answer may take hours, and a pending
call wouldn't survive a dropped connection.

The app uses our own code: matching replies to calls took about 95 lines in a prototype. What the
extension uses is its own choice, since both sides only have to follow the standard.

## Alternatives

- **[`jsonrpsee`](https://github.com/paritytech/jsonrpsee).** Its server can't call the
  extension. Its client can, over the accepted socket, but adds 9 crates to replace those 95
  lines.
- **[`yerpc`](https://crates.io/crates/yerpc).** Little used, adds about 30 crates, and a call
  waiting when the connection drops never returns.
- **Socket.IO.** Replaces plain WebSocket with its own protocol and brings a much larger
  client into the extension.
- **[Agent Client Protocol](https://agentclientprotocol.com).** Designed for a client that runs
  the agent itself, while our extension joins a session someone may also be typing into.
- **[Agent Host Protocol](https://microsoft.github.io/agent-host-protocol/).** Keeps clients in
  sync with agent sessions, but describes a chat for display. Pi's full history would still
  need our own messages, and the extension would have to translate every Pi event.

## Consequences

Every call needs a timeout, and a dropped connection has to end the calls still waiting on it.

Reconnecting is ours to write too, in the extension.
