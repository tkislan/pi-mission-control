# Pi Mission Control

A remote control center for the [Pi coding agent](https://pi.dev), written in Rust. Control
goes both ways: someone away from the machine running Pi sees what its sessions are doing,
and sends prompts, steering messages, and aborts back to them. The app keeps no copy of
session history: it reads it from the host that runs each session
([0033](docs/adr/0033-route-sessions-to-the-host.md)).

This repository holds the app: a server with a web UI where users sign in. On each machine, a
host program runs Pi sessions headless, connects to the app over a WebSocket, and authenticates
with a user's API key ([0032](docs/adr/0032-run-sessions-in-a-host-program.md)). The host is
[dev-host](https://github.com/tkislan/dev-host), which replaces the TypeScript extension in
[pi-remote-control](https://github.com/tkislan/pi-remote-control). A change to the messages
between the app and the host affects both.

`docs/README.md` lists what is decided and what is still open. Don't settle an open question
as a side effect of another task: propose an answer, get the user's agreement, then record
it.

## Writing Rust

Follow Microsoft's
[Pragmatic Rust Guidelines](https://microsoft.github.io/rust-guidelines/agents/index.html) in the
Rust you write, change, or review. Once you know which code a task touches, and before you edit
it, download the single-file version, list its guidelines, and read the ones that apply:

```sh
curl -fsSL https://microsoft.github.io/rust-guidelines/agents/all.txt -o /tmp/rust-guidelines.txt
grep -n '^## .*(M-' /tmp/rust-guidelines.txt   # every guideline, with its line number
```

Don't open it with a web fetch tool: the file is about 34,000 tokens, and those tools cut or
summarize it.

This file and `docs/adr/` win where they differ from the guidelines. Tests use a real Postgres
instead of mocked I/O ([0020](docs/adr/0020-test-against-a-real-postgres.md)), for example, and a
crate the guidelines recommend, such as `mimalloc`, is still a dependency to ask about. Don't
rewrite code a task doesn't touch just to match them.

Keep unit tests out of source files, in a file next to them: the tests of `something.rs` are in
`something_tests.rs`, and `something.rs` ends with

```rust
#[cfg(test)]
#[path = "something_tests.rs"]
mod tests;
```

The tests of a crate's `lib.rs` are in `tests.rs`, where Rust looks without `#[path]`.

Tests that start the whole server, through `test_server.rs`, belong to the module they exercise, such
as `hosts.rs`, not to `app.rs`. The ones that also run the real dev-host are in `src/dev_host_tests/`,
with a file for each area, such as `files.rs`. The ones that open the web UI in a browser are in
`src/browser_tests.rs`. Don't declare a module inside a file loaded with `#[path]`: `mod hosts;` in
there loads the production `hosts.rs`.

## Knowledge base

`docs/` is this project's memory. Your session ends and the next agent starts with nothing
but this repository, so anything worth knowing that isn't in the code goes there.

**Before you start a task**, read `docs/README.md` and open the entries that touch it.

**As part of the same change**, record what the task produced:

| What you have | Where it goes |
|---|---|
| A decision between real alternatives that would be costly to reverse: architecture, protocol, dependency, data format, security | A new `docs/adr/NNNN-short-title.md`, in the format of `docs/adr/0001-project-knowledge-in-docs.md` |
| A fact the code can't show: how Pi behaves, a protocol quirk, the root cause of a surprising bug, an approach that failed and why | `docs/kb/<topic>.md`, one topic per file |
| An open question raised or answered | The list in `docs/README.md` |

- Decisions the user makes in conversation count. Write them down; the chat is not kept.
- Add a line to `docs/README.md` for every new file. An entry missing from the index won't
  be found.
- Update an existing note before creating a new one.
- Never rewrite an ADR that has reached `main`. Write a new one and set the old one's status
  to `Superseded by NNNN`.
- Correct `docs/kb/` notes in place, and delete them when they stop being true. Say how you
  know each fact: a link, a test, or the Pi version you observed it on.
- When code and docs disagree, find out which is wrong and fix it in the same change.
- Leave out guesses, task progress, plans, and anything the code or git history already
  shows.

**Before you call a task done**, check whether it made a decision or taught you something
the next agent would need. If it did, it isn't done until that is written down.

## Layout

| Crate | What belongs there |
|---|---|
| `crates/server` | The server: API, database, connections from hosts |
| `crates/protocol` | Messages exchanged with UI clients and hosts |
| `crates/client` | Nothing yet: later the state and logic shared by every UI ([0050](docs/adr/0050-keep-ui-state-in-dioxus-for-now.md)) |
| `crates/ui` | The Dioxus app: screens, their state, requests to the server, and `examples/gallery.rs`, which shows each screen and component to people and tests |

In `crates/ui/src`, each component is in a file named after it, in the directory of its group. Only `App`, in `main.rs`,
and `Styles` are in no group. `app/` is part of the app that `main.rs` starts, and its components know the routes and
make the requests. The components in the other directories belong to the library: they only get data, so the gallery can
show them too.

`crates/ui/editor` holds the JavaScript that shows a file with CodeMirror. `mise run editor` bundles it into
`crates/ui/assets/editor.js`.

## Commands

```sh
mise install                      # the Dioxus and Diesel CLIs, cargo-deny, Tailwind, daisyUI, xterm.js and Node: once per machine, and after a change to mise.toml
docker compose up -d --wait       # Postgres, for the server and its tests, and a browser for the tests that open the web UI
# the web UI's stylesheet, CodeMirror to show files, and xterm.js for terminals, which `crates/ui` doesn't compile without: before the first `cargo` command
mise run css && mise run editor && mise run xterm

# before the server's first start, and after adding a migration: applies migrations, updates schema.rs
# (if you set DATABASE_URL for the server, use that URL here)
(cd crates/server && diesel migration run --database-url postgres://postgres:postgres@localhost:5432/pi_mission_control)
cargo run -p pi-mission-control   # the server
# the API key that a host connects with, which the server's first start creates
docker compose exec postgres psql -U postgres -d pi_mission_control -Atc 'SELECT key FROM api_keys'
mise run css --watch              # the web UI's stylesheet, rebuilt as you edit: in a second terminal, next to `dx serve`
# the web UI, rebuilt as you edit: needs the server running next to it, whose development account is in crates/server/src/settings.rs
dx serve --package ui
dx serve --package ui --example gallery   # its screens and components, one at a time with fixed data
# creates the database that tests copy: before the first `cargo test`, and after adding or changing a migration
(cd crates/server && diesel database reset --no-default-migration --database-url postgres://postgres:postgres@localhost:5432/test_template)
mise run dev-host                 # the dev-host that the server's tests run: before the first `cargo test`, and to get its latest version
# builds the pages that the tests of the web UI and of the server open: before the first `cargo test`, and after changing the web UI
mise run css && mise run editor && mise run xterm && dx build --package ui && dx build --package ui --example gallery
# saves new screenshots, to look at and commit: after changing how a page looks
UPDATE_SCREENSHOTS=1 cargo test -p ui
# after changing a message that hosts send or receive: rewrites the schemas in crates/protocol
cargo run -p protocol --example schema

cargo test
cargo fmt --check
cargo clippy --all-targets -- -D warnings
```

The last three must pass before a change is done. CI runs them on every pull request, builds the
web UI, and fails if `schema.rs` doesn't match the migrations or if
`cargo deny check advisories licenses sources` finds a problem. After changing a `uses:` line in
`.github/workflows/`, run [`gh actions-lock`](https://github.com/github/gh-actions-lock), or CI
fails.

Development needs no environment variables: a debug build has a value for each setting in
`crates/server/src/settings.rs`, and a variable overrides it. A release build has no such values
([0037](docs/adr/0037-development-settings-in-debug-builds.md)).

`rust-toolchain.toml` pins the toolchain and rustup installs it on first use. The Dioxus CLI in
`mise.toml` and the `dioxus` crate have to stay on the same version.

## Constraints

- **Ask before adding a dependency**, and record the choice as an ADR. One that is already
  decided, such as Diesel or `comrak`, is added with the first code that uses it.
- **Sending a message to Pi amounts to running shell commands on its machine.** Every path
  that accepts remote input is authenticated from its first version, including in
  development.
- **This repository is public.** Keep credentials, private hostnames, and real session
  transcripts out of code, fixtures, and `docs/`.
- **Pi's SDK, RPC mode, and extension API change between releases.** Check the docs
  ([SDK](https://pi.dev/docs/latest/sdk), [RPC](https://pi.dev/docs/latest/rpc),
  [extensions](https://pi.dev/docs/latest/extensions)) for the version in use instead of relying
  on memory. The npm package is `@earendil-works/pi-coding-agent`; older material uses its
  former name, `@mariozechner/pi-coding-agent`.

## Cases to leave alone

Don't write code or tests for these cases, and don't report them in a review of code or a plan:

- **serde accepts more forms from a host than the schema does**: an array in place of an object, or
  `{"open": null}` in place of `"open"`. The host is our own program, and its types come from the
  schema. This is only about messages from a host: a REST body still goes through `parse_object`.
- **An app and a host of different versions**, such as a host that doesn't know a call yet. This
  holds until the first release.
