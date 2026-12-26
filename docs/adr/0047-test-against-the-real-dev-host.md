# 0047: Test the server against the real dev-host

- Status: Accepted
- Date: 2026-12-26

## Context

In the server's tests, the tests themselves play the host over a WebSocket
([0020](0020-test-against-a-real-postgres.md), [0040](0040-test-clients.md)). Nothing noticed when the server and the
real host program, [dev-host](https://github.com/tkislan/dev-host), stopped understanding each other. dev-host is
public, and Node runs its TypeScript source without a build.

## Decision

Some of the server's tests start the real dev-host and connect it to the real server. They check its registration, its
git status, and its file operations.

`mise run dev-host` downloads the latest `main` of dev-host into `target/dev-host`, on developers' machines and in CI.
`mise.toml` pins the Node version that runs it.

The tests that play the host themselves stay, because only they can send wrong or late answers.

## Alternatives

- **A pinned commit of dev-host.** Every run would test the same code, but someone has to move the pin for every change
  in dev-host.
- **An executable that dev-host's CI would build and keep as a GitHub Actions artifact.** It would expire after at most
  90 days, and downloading it needs a GitHub login even though the repository is public.

## Consequences

A change in dev-host can fail this repository's CI without a change here.

A pull request that changes messages in a way the current dev-host doesn't understand fails these tests. While it is
open, it can clone dev-host's branch instead. dev-host's change then merges first, and the clone goes back to `main`
before this one merges.

The server's tests need Node and npm. They also need `mise` on the `PATH`, because they ask it where the pinned Node is:
the first `node` on the `PATH` can be another version.

They run only on Linux. A child process there keeps running when its parent dies, unless it asks for a signal, so the
tests start dev-host through Linux's `setpriv`. Without it, a test run that was killed left dev-host behind.

On a developer's machine, the tests run the dev-host that was downloaded last, which can be older than its `main`.
