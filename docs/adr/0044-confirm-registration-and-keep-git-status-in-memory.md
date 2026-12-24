# 0044: Confirm a host's registration, and keep its last git status in memory

- Status: Accepted
- Date: 2026-12-24

## Context

A host registers with the server ([0039](0039-identify-hosts-by-name.md)) but doesn't learn whether that worked. The
host list should also show the branch and commit of the git checkout that a host works in. Only the server makes
JSON-RPC calls ([0007](0007-json-rpc-over-the-websocket.md)).

## Decision

Once the server has saved a host, it confirms the registration with a `registered` notification. A refused host never
gets one.

A host reports its git status by itself, in a `gitStatus` notification: after each `registered`, and whenever the status
changes. The status is `null` when the host isn't in a git repository.

The server keeps only the last status of each host, in memory, and only a `gitStatus` message changes it. It stays when
the host disconnects, because most hosts are back within seconds.

## Alternatives

- **Make `register` a call that the server answers.** That is how JSON-RPC reports whether something worked, but the
  host would then make calls, which 0007 leaves to the server.
- **Let the server call a host for its status.** The host would still have to send a notification when the status
  changes, so the same data would arrive in two ways.
- **Store the status in Postgres.** It would survive a restart of the server, at the cost of a migration and a write on
  every commit and branch switch.
- **Forget the status when the host disconnects.** The list would never show an old status, but would lose it on every
  short network failure.

## Consequences

A restart of the server loses every status, until each host registers again and sends its own.

The list can show an old status for an offline host; its `state` tells that it may be old.

The status isn't in Postgres, and the web UI doesn't show it yet.

`status` is required in the schema and can be `null`. That takes `schemars`' `for_serialize()`, because `schema_for!`
leaves an `Option` field out of `required`.
