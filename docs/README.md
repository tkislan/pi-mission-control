# Knowledge base

Index of what is known and decided about this project. `AGENTS.md` says when and how to add
to it.

## Decisions

- [0001: Keep project knowledge in `docs/`](adr/0001-project-knowledge-in-docs.md)
- [0002: Attach to Pi through an extension](adr/0002-attach-through-a-pi-extension.md), superseded by 0032
- [0003: Connect the app and the extension over WebSocket](adr/0003-websocket-transport.md)
- [0004: Pair the extension and the app with an API key](adr/0004-api-key-pairing.md), partly superseded by 0038
- [0005: Control sessions from a web UI with password sign-in](adr/0005-web-ui-with-password-sign-in.md), partly superseded by 0049
- [0006: Generate the protocol's TypeScript types from Rust through JSON Schema](adr/0006-protocol-types-from-json-schema.md)
- [0007: Use JSON-RPC 2.0 over the WebSocket, with the app as the only caller](adr/0007-json-rpc-over-the-websocket.md), partly superseded by 0059
- [0008: Keep a copy of session history in the app's database](adr/0008-sync-session-history.md), superseded by 0027
- [0009: Store data in Postgres](adr/0009-store-data-in-postgres.md)
- [0010: Query Postgres with Diesel](adr/0010-query-postgres-with-diesel.md), partly superseded by 0036
- [0011: Share client logic in a Rust core built with Crux, under native apps](adr/0011-share-client-logic-in-a-rust-core.md), postponed by 0050
- [0012: Serve UI clients over REST and server-sent events](adr/0012-rest-and-sse-for-ui-clients.md), partly superseded by 0033, 0049, and 0058
- [0013: Build the web UI with Dioxus](adr/0013-build-the-web-ui-with-dioxus.md)
- [0014: Serve HTTP with axum](adr/0014-serve-http-with-axum.md)
- [0015: Create the first account from environment variables](adr/0015-first-account-from-environment-variables.md), partly superseded by 0037
- [0016: End a sign-in after 7 idle days, or 30 days at most](adr/0016-sign-in-lifetime.md), partly superseded by 0049
- [0017: Keep every session the extension sends](adr/0017-keep-every-session-the-extension-sends.md), superseded by 0033
- [0018: Pass dependencies by hand](adr/0018-pass-dependencies-by-hand.md)
- [0019: Ship one container, configured by environment variables](adr/0019-ship-one-container.md), partly superseded by 0037 and 0049
- [0020: Test against a real Postgres, in GitHub Actions](adr/0020-test-against-a-real-postgres.md)
- [0021: Style the web UI with Tailwind, for phones first](adr/0021-style-the-web-ui-with-tailwind.md), partly superseded by 0043
- [0022: Refuse a prompt that can't be delivered now](adr/0022-refuse-undeliverable-prompts.md), partly superseded by 0048 and 0056
- [0023: Use widely adopted libraries for the server's basics](adr/0023-server-libraries.md), partly superseded by 0049
- [0024: Build the web UI's parts from daisyUI, comrak, and gloo-net](adr/0024-web-ui-libraries.md), partly superseded by 0043 and 0054
- [0025: Watch dependencies with Dependabot and cargo-deny](adr/0025-keep-dependencies-current.md), partly superseded by 0043
- [0026: Answer Pi's questions from the web UI](adr/0026-answer-pis-questions-from-the-web-ui.md), superseded by [dev-host's 0005](https://github.com/tkislan/dev-host/blob/main/docs/adr/0005-run-sessions-through-the-pi-sdk.md)
- [0027: Sync sessions by last entry and entry count](adr/0027-sync-sessions-by-last-entry-and-count.md), superseded by 0033
- [0028: Store sessions and entries in two tables, and parse entries when reading](adr/0028-store-sessions-in-two-tables.md), superseded by 0033
- [0029: Link streamed answers to their entries with live IDs, and keep them in memory only](adr/0029-link-streamed-answers-by-live-id.md), superseded by 0030
- [0030: Link streamed answers to their entries with live IDs, and continue them after a reconnect](adr/0030-continue-streamed-answers-after-a-reconnect.md), partly superseded by 0033
- [0031: Sync subagent sessions from their files](adr/0031-sync-subagent-sessions-from-their-files.md), partly superseded by 0033
- [0032: Run Pi sessions headless in a host program on each machine](adr/0032-run-sessions-in-a-host-program.md), partly superseded by 0048 and 0056
- [0033: Route sessions to their host instead of storing them](adr/0033-route-sessions-to-the-host.md), partly superseded by 0039 and 0049
- [0034: Stay with Pi as the agent, not goose or Rig](adr/0034-stay-with-pi.md)
- [0035: Give the first account no special rights, and require 15 characters in its password](adr/0035-first-account-rights-and-password.md), partly superseded by 0049
- [0036: Run migrations with the Diesel CLI, not when the server starts](adr/0036-run-migrations-with-the-diesel-cli.md)
- [0037: Build development settings into debug builds, and require variables in release builds](adr/0037-development-settings-in-debug-builds.md)
- [0038: Generate one API key with the first account, and store it as it is](adr/0038-api-keys-for-the-first-version.md), partly superseded by 0046 and 0049
- [0039: Identify a host by its name, and refuse a second connection with it](adr/0039-identify-hosts-by-name.md)
- [0040: Test the server with reqwest and tokio-tungstenite](adr/0040-test-clients.md)
- [0041: Read the API key from its header with a regular expression](adr/0041-read-the-api-key-header-with-regex.md)
- [0042: Test the web UI from Rust, in a browser from a container](adr/0042-test-the-web-ui-in-a-browser.md), partly superseded by 0055
- [0043: Update dependencies with Renovate, and pin Tailwind and daisyUI for it](adr/0043-update-dependencies-with-renovate.md)
- [0044: Confirm a host's registration, and keep its last git status in memory](adr/0044-confirm-registration-and-keep-git-status-in-memory.md)
- [0045: Send file contents as base64 in the JSON](adr/0045-send-file-contents-as-base64-in-the-json.md)
- [0046: Let the app reach every file that the host's user can](adr/0046-reach-every-file-of-the-hosts-user.md), partly superseded by 0049
- [0047: Test the server against the real dev-host](adr/0047-test-against-the-real-dev-host.md)
- [0048: Start a session with a prompt, and read it whole](adr/0048-start-and-read-sessions.md), partly superseded by 0049 and 0056
- [0049: Sign in with a JWT, and let API keys only connect hosts](adr/0049-sign-in-with-a-jwt.md), partly superseded by 0058
- [0050: Keep the web UI's state in Dioxus for now](adr/0050-keep-ui-state-in-dioxus-for-now.md)
- [0051: Give each page of the web UI its own URL with the Dioxus router](adr/0051-give-each-page-a-url.md), partly superseded by 0054, 0055, and 0058
- [0052: Change a host's git checkouts through the app](adr/0052-change-a-hosts-checkout.md)
- [0053: Allow only lowercase letters, digits, `-`, and `_` in a host's name](adr/0053-limit-host-names.md)
- [0054: Fold the agent's steps between two texts into one line](adr/0054-fold-the-agents-steps.md), partly superseded by 0055
- [0055: Split the web UI into three panels](adr/0055-split-the-web-ui-into-three-panels.md), partly superseded by 0060 and 0062
- [0056: Send prompts to existing sessions, and queue them while the agent works](adr/0056-send-prompts-to-existing-sessions.md)
- [0057: Read a branch's pull request when a client asks](adr/0057-read-a-branchs-pull-request.md)
- [0058: Open terminals from the web UI](adr/0058-open-terminals-from-the-web-ui.md), partly superseded by 0062
- [0059: Tag what the server sends as a call or a notification](adr/0059-tag-calls-and-notifications.md)
- [0060: Show a host's files in the right panel, with CodeMirror](adr/0060-read-files-in-the-right-panel.md), partly superseded by 0062
- [0061: Connect terminals in Rust, and leave only xterm.js to JavaScript](adr/0061-connect-terminals-in-rust.md)
- [0062: Show terminals in the right panel](adr/0062-show-terminals-in-the-right-panel.md)
- [0063: Lay pages as sheets on one surface](adr/0063-lay-pages-as-sheets-on-one-surface.md)

## Before the first production deployment

- Reject sign-ins that were ended or stolen ([0049](adr/0049-sign-in-with-a-jwt.md)).
- Limit password guessing.
- Store API keys as hashes ([0038](adr/0038-api-keys-for-the-first-version.md)).

## After the first version

- Notify people when an agent finishes or waits for them, in the browser as well as on phones.
- Search session history.
- Accept settings as command-line arguments as well as environment variables, which changes
  [0019](adr/0019-ship-one-container.md).

## Knowledge

- [What a Pi extension can and can't do for a remote user](kb/pi-extension-reach.md)
- [How Pi's sessions behave](kb/pi-sessions.md)
- [How other web UIs for Pi show sessions](kb/other-pi-web-uis.md)
- [What opencode v2 offers a remote control app](kb/opencode-v2.md)
- [Databases for the server's tests](kb/test-databases.md)
- [Testing the web UI's components and screens](kb/ui-testing.md)
- [What axum's documentation doesn't say](kb/axum.md)

How the host runs Pi, how Pi's subagents are stored, and how to run Pi without a real model are in
[dev-host's knowledge base](https://github.com/tkislan/dev-host/blob/main/docs/README.md).

## Open questions

- Should the app control opencode as well as Pi? opencode builds in subagents and questions, but
  already ships its own remote control for one machine ([what it offers](kb/opencode-v2.md)).
- What does the app show for a run that ended when its host restarted?
- How does a host send more than 16 MiB, such as a long session's history? The server accepts at most 16 MiB in one
  WebSocket frame, and 64 MiB in a message split into several (axum's defaults). Node 26.15.1's client was
  disconnected when it sent 17 MiB (observed 2026-12-24). For now, a host refuses to send a transcript above 4 MiB
  ([0048](adr/0048-start-and-read-sessions.md)). Paging will work the same way in every endpoint that needs it, the list
  of sessions included.
- When should file contents be streamed instead of sent in one message, for files above 2 MiB and for slow links
  ([0045](adr/0045-send-file-contents-as-base64-in-the-json.md))?
- Should notifications move into the first version? A question from Pi can now be answered only from the web UI.
- Does the [Agent Client Protocol](https://agentclientprotocol.com) fit between the app and the host?
  [0007](adr/0007-json-rpc-over-the-websocket.md) rejected it because the extension joined sessions someone might
  be typing into. The host runs each session itself, but can continue one that is still open in a terminal
  ([0056](adr/0056-send-prompts-to-existing-sessions.md)).
