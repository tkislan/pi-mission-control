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
- [0007: Use JSON-RPC 2.0 over the WebSocket, with the app as the only caller](adr/0007-json-rpc-over-the-websocket.md)
- [0008: Keep a copy of session history in the app's database](adr/0008-sync-session-history.md), superseded by 0027
- [0009: Store data in Postgres](adr/0009-store-data-in-postgres.md)
- [0010: Query Postgres with Diesel](adr/0010-query-postgres-with-diesel.md)
- [0011: Share client logic in a Rust core built with Crux, under native apps](adr/0011-share-client-logic-in-a-rust-core.md)
- [0012: Serve UI clients over REST and server-sent events](adr/0012-rest-and-sse-for-ui-clients.md)
- [0013: Build the web UI with Dioxus](adr/0013-build-the-web-ui-with-dioxus.md)
- [0014: Serve HTTP with axum](adr/0014-serve-http-with-axum.md)
- [0015: Create the first account from environment variables](adr/0015-first-account-from-environment-variables.md)
- [0016: End a sign-in after 7 idle days, or 30 days at most](adr/0016-sign-in-lifetime.md)
- [0017: Keep every session the extension sends](adr/0017-keep-every-session-the-extension-sends.md)
- [0018: Pass dependencies by hand](adr/0018-pass-dependencies-by-hand.md)
- [0019: Ship one container, configured by environment variables](adr/0019-ship-one-container.md)
- [0020: Test against a real Postgres, in GitHub Actions](adr/0020-test-against-a-real-postgres.md)
- [0021: Style the web UI with Tailwind, for phones first](adr/0021-style-the-web-ui-with-tailwind.md)
- [0022: Refuse a prompt that can't be delivered now](adr/0022-refuse-undeliverable-prompts.md)
- [0023: Use widely adopted libraries for the server's basics](adr/0023-server-libraries.md)
- [0024: Build the web UI's parts from daisyUI, comrak, and gloo-net](adr/0024-web-ui-libraries.md)
- [0025: Watch dependencies with Dependabot and cargo-deny](adr/0025-keep-dependencies-current.md)
- [0026: Answer Pi's questions from the web UI](adr/0026-answer-pis-questions-from-the-web-ui.md)
- [0027: Sync sessions by last entry and entry count](adr/0027-sync-sessions-by-last-entry-and-count.md)
- [0028: Store sessions and entries in two tables, and parse entries when reading](adr/0028-store-sessions-in-two-tables.md)
- [0029: Link streamed answers to their entries with live IDs, and keep them in memory only](adr/0029-link-streamed-answers-by-live-id.md), superseded by 0030
- [0030: Link streamed answers to their entries with live IDs, and continue them after a reconnect](adr/0030-continue-streamed-answers-after-a-reconnect.md)
- [0031: Sync subagent sessions from their files](adr/0031-sync-subagent-sessions-from-their-files.md)

## Before the first production deployment

- Reject sign-ins that were ended or stolen ([0016](adr/0016-sign-in-lifetime.md)).
- Limit password guessing.

## After the first version

- Notify people when an agent finishes or waits for them, in the browser as well as on phones.
- Search session history.
- Start a session on a machine where Pi isn't running. That takes a small program on the machine that
  starts Pi ([why](kb/pi-extension-reach.md)).

## Knowledge

- [What a Pi extension can and can't do for a remote user](kb/pi-extension-reach.md)
- [How Pi's sessions behave](kb/pi-sessions.md)
- [How Pi's subagents reach the app](kb/pi-subagents.md)
- [Running Pi without a real model](kb/pi-with-a-fake-model.md)
- [How other web UIs for Pi show sessions](kb/other-pi-web-uis.md)

## Open questions

None at the moment.
