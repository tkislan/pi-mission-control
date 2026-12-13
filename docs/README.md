# Knowledge base

Index of what is known and decided about this project. `AGENTS.md` says when and how to add
to it.

## Decisions

- [0001: Keep project knowledge in `docs/`](adr/0001-project-knowledge-in-docs.md)
- [0002: Attach to Pi through an extension](adr/0002-attach-through-a-pi-extension.md)
- [0003: Connect the app and the extension over WebSocket](adr/0003-websocket-transport.md)
- [0004: Pair the extension and the app with an API key](adr/0004-api-key-pairing.md)
- [0005: Control sessions from a web UI with password sign-in](adr/0005-web-ui-with-password-sign-in.md)
- [0006: Generate the protocol's TypeScript types from Rust through JSON Schema](adr/0006-protocol-types-from-json-schema.md)
- [0007: Use JSON-RPC 2.0 over the WebSocket, with our own code and the app as the only caller](adr/0007-json-rpc-over-the-websocket.md)
- [0008: Keep a copy of session history in the app's database](adr/0008-sync-session-history.md)
- [0009: Store data in Postgres](adr/0009-store-data-in-postgres.md)
- [0010: Query Postgres with Diesel](adr/0010-query-postgres-with-diesel.md)
- [0011: Share client logic in a Rust core built with Crux, under native apps](adr/0011-share-client-logic-in-a-rust-core.md)
- [0012: Serve UI clients over REST and server-sent events](adr/0012-rest-and-sse-for-ui-clients.md)
- [0013: Build the web UI with Dioxus](adr/0013-build-the-web-ui-with-dioxus.md)
- [0014: Serve HTTP with axum](adr/0014-serve-http-with-axum.md)
- [0015: Create the first account from environment variables](adr/0015-first-account-from-environment-variables.md)
- [0016: End a sign-in after 7 idle days, or 30 days at most](adr/0016-sign-in-lifetime.md)
- [0017: Keep every session the extension sends](adr/0017-keep-every-session-the-extension-sends.md)

## Before the first production deployment

- Reject sign-ins that were ended or stolen ([0016](adr/0016-sign-in-lifetime.md)).

## Knowledge

- [What a Pi extension can and can't do for a remote user](kb/pi-extension-reach.md)

## Open questions

For the server:

- Are dependencies passed by hand, or through a dependency injection crate?
- Where do settings come from, the key that signs sign-in tokens in particular?
- What terminates HTTPS, how is the app shipped, and can more than one server process run?
- What limits password guessing?
- How do tests get a Postgres, and what does CI run?
- How is the web UI styled, and is it designed for phones first?

For the Pi extension:

- Who may make calls? [0007](adr/0007-json-rpc-over-the-websocket.md) says only the app, with our own
  code on both sides. The extension's
  [own decision](https://github.com/tkislan/pi-remote-control/blob/main/docs/decisions/0003-speak-json-rpc-with-vscode-jsonrpc.md)
  is to use `vscode-jsonrpc`, with both sides starting requests.
- Which remote actions does the first version have beyond prompts, steering messages, and aborts?
- What happens to a prompt sent while the machine is offline, or whose reply never arrives?

For later:

- Are people notified when an agent finishes or waits for them?
- Is session history searchable?
