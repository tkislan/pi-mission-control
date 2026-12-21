# What opencode v2 offers a remote control app

Read on 2026-12-21 in the docs and source of [anomalyco/opencode](https://github.com/anomalyco/opencode/tree/v2.6.6) at
v2.6.6, released 2026-12-20, without running it. Paths below are in that tree.

## How clients reach it

- **The terminal UI is a client of a shared server.** By default every `opencode` client on a machine finds or starts
  one background server per user account, and that server owns sessions, permissions, and tool execution
  (`services/site/src/docs/content/cli/index.mdx`). An HTTP client reaches a session open in a terminal without a
  plugin. `--standalone`, `--server <url>`, `opencode acp`, and `opencode service set disabled true` run a private
  server instead.
- **The shared server's URL, PID, version, and password are in `~/.local/state/opencode/service.json`** (under
  `$XDG_STATE_HOME`). `@opencode/client/service` reads it (`packages/client/src/service-probe.ts`,
  `packages/client/src/effect/service.ts`); the file's format isn't documented.
- **Auth is HTTP Basic** with the username `opencode`, or a token from a pairing link used as the password. With no
  password set, nothing is checked (`packages/server/src/auth.ts`). The client docs show a `Bearer` header, which the
  server doesn't parse.
- **opencode ships its own remote control.** The server serves a web UI. `opencode pair` prints one-time links and a QR
  code for it and for opencode's iOS and Android apps. `opencode pair --remote` exposes the server through an
  [OpenTunnel](https://github.com/anomalyco/opentunnel) relay, `opentunnel.xyz` or a self-hosted one, so the machine
  needs no open port (`services/site/src/docs/content/cli/web.mdx`). Phones get push notifications for permission
  prompts, questions, and finished or failed turns, and can answer a permission or a one-field question from the
  notification (`specs/v2/push.md`).
- **History stays on the machine**, in SQLite at `~/.local/share/opencode/opencode.db` (`packages/cli/src/database-path.ts`).
  Each server has its own password and is paired on its own.

## The HTTP API

- **All of it is under `/api` and labelled experimental.** The OpenAPI document (`packages/protocol/openapi.json`) is
  version `0.0.1`, "Experimental HttpApi surface". v2 replaced v1's server API and plugin API outright
  (`services/site/src/docs/content/migrate-v1.mdx`), and removed the `session.compacted` event during v2
  (`CHANGELOG.md`). Minor versions came every one to three weeks, from v2.2.0 on 2026-10-27 to v2.6.0 on 2026-12-17.
  v1's last release was 1.19.6, on 2026-11-17.
- **A remote controller's needs are routes** (`packages/protocol/src/groups/session.ts`, `permission.ts`): sessions in
  every directory (`GET /api/session`), their messages (`GET /api/session/:id/message`, paged by message ID), new
  sessions, prompts with `delivery: steer|queue` and an `id` that makes a retry safe, interrupt, slash commands, shell
  commands, the model and agent, fork, revert, and compaction.
- **There are two event feeds.** `GET /api/event` covers every session over SSE but is "volatile by contract": nothing
  is replayed, and a connection that falls 4,096 events behind is closed (`packages/protocol/src/groups/event.ts`,
  `specs/v2/event-stream-architecture.md`). `GET /api/experimental/session/:id/log?after=<seq>&follow=true` replays one
  session's durable events after a sequence number counted per session, then continues live without a gap
  (`specs/v2/session.md`).
- **History is event-sourced**: an event table keyed by session and sequence number, projected into sessions, messages,
  and parts (`packages/core/src/event/sql.ts`, `packages/core/src/session/sql.ts`).
- **Streamed text is separate from stored text.** `session.text.delta` and `session.reasoning.delta` are live only, and
  name the assistant message's ID and the position of the text in it. `session.text.ended` is stored and holds the
  whole text (`packages/schema/src/session-event.ts`).

## Built in, where Pi needs extensions

- **Subagents.** The `subagent` tool starts a child session with `parentID`, stored and streamed like any other session,
  always in the background. Several can run at once, nested two deep by default (`packages/core/src/tool/plugin/subagent.ts`,
  `packages/schema/src/config/experimental.ts`). `GET /api/session?parentID=<id>` lists a session's children.
- **Questions and permission prompts.** The `question` tool opens a form, and a permission rule set to `ask` opens a
  request. Both are listed and answered over HTTP (`…/form/:formID/reply`, `…/permission/:requestID/reply` with
  `once`, `always`, or `reject`), and the first reply wins (`packages/core/src/form.ts`, `packages/core/src/permission.ts`).
  Both are kept in memory only and aren't in the session log, so a client that reconnects lists them again. The default
  policy asks only before reading `.env` files (`services/site/src/docs/content/permissions.mdx`).
- **Plugins load per project directory**, and unload when the directory has had no session activity for 60 minutes
  (`packages/core/src/plugin/supervisor.ts`, `experimental.location_idle_timeout`), which makes a plugin a poor home
  for one connection per machine.

## Embedding opencode instead of connecting to it

- **`@opencode/sdk` exposes the same API, not more.** It runs the server's HTTP router in memory, without a listener, behind
  the same generated client as `@opencode/client`: the same routes, the experimental ones included, and the same event
  feed. Its database is in memory unless `database.path` is given (`packages/sdk/src/opencode.ts`,
  `packages/sdk/src/internal/host.ts`). A server plugin's `ctx.event.subscribe()` is that same public feed too
  (`services/site/src/docs/content/build/plugins/server.mdx`).
- **An embedded host is a separate server.** The `opencode` typed in a terminal connects to the shared background
  service, not to it. A session's run, its pending questions and permission prompts, and its live events stay in the
  process that runs it (`specs/v2/session.md`, `packages/core/src/form.ts`).
- **The default `opencode` command replaces a shared service of another version**: it stops the registered service and
  starts its own. `opencode --server <url>` only prints a warning (`packages/cli/src/commands/handlers/default.ts`,
  `packages/cli/src/services/server-connection.ts`).
- **Each process resumes unfinished runs when it starts.** It resumes every session whose execution claim was never
  released, and the spec says a claim is no proof that the process that made it is still alive (`specs/v2/session.md`).
- **`@opencode/core` and `@opencode/server` are on npm**, but the contracts opencode documents are the HTTP API and the
  shared schema (`specs/v2/README.md`), plus the client, SDK, and plugin APIs.
- **opencode doesn't update itself by default.** The `update` setting defaults to `notify`
  (`packages/cli/src/services/updater.ts`), so the server's version changes when its user upgrades it.

## From Rust

- **The agent is TypeScript.** Sessions, tools, providers, and permissions are in `packages/core`, on Effect, and run
  on Node or Bun. The Rust packages are clients or helpers: the desktop app (`packages/desktop`), a terminal UI that
  isn't released yet (`packages/cli-rs`, "a client of the TypeScript `opencode` server"), a library for calling models
  (`packages/ai-rs`), and a terminal daemon (`packages/process-daemon`).
- **opencode has a Rust client for its API.** `opencode-api` in `packages/cli-rs/crates/api` is generated from the same
  contract: a typed method per route, `experimental_session_log` included, plus SSE events and sockets.
  `opencode-service` in `packages/cli-rs/crates/service` finds or starts the shared server. Both are MIT but set
  `publish = false`, so they aren't on crates.io. A scratch program built against both, as path dependencies, with Rust
  1.100.1 on 2026-12-21; it wasn't run against a live server, and a git dependency wasn't tried.

## How OpenChamber reaches it

[OpenChamber](https://github.com/openchamber/openchamber/tree/bb5c782e42f42449daf458f0217c661e4083684f) (13,927 GitHub
stars) is a desktop, web, VS Code, and phone UI for opencode. Read in its source on 2026-12-21, not run; paths below
are in that tree.

- **Its UIs use only the HTTP API**, through `@opencode/client` pinned to an exact opencode version, 2.6.6, the latest
  release. That includes about 20 experimental methods, `experimental.generate.text` most of all, but not the
  session log.
- **It catches up by reloading.** On every `server.connected`, which starts each new event connection, it marks loaded
  history stale and fetches sessions and messages again through the ordinary routes (`packages/ui/src/sync/sync-event-dispatch.ts`,
  `packages/ui/src/sync/event-reducer.ts`).
- **By default it runs its own opencode server** as a child process: the user's `opencode` binary, or `opencode serve`
  rebuilt from `@opencode/server` and its dependencies, pinned to the same version. The rebuilt server uses the same
  `opencode.db` as the user's own `opencode`, and patches parts of opencode at bundle time
  (`packages/web/opencode-server/DOCUMENTATION.md`).
- **Connecting to the shared service is a setting, off by default** (`useGlobalOpenCodeService`). It finds the service
  through `@opencode/client/service` (`packages/web/server/lib/opencode/shared-service.ts`).
