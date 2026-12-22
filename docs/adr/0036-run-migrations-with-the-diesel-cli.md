# 0036: Run migrations with the Diesel CLI, not when the server starts

- Status: Accepted
- Date: 2026-12-22

## Context

[0010](0010-query-postgres-with-diesel.md) had the server run its migrations when it starts. Changing the schema should
be a step of its own, with its own command and its own result, not a side effect of connecting to the database.

## Decision

The server never changes the schema. `diesel migration run` applies the migrations in `crates/server/migrations`, in
development and in production.

A deployment runs it to completion before it starts the server. The image ([0019](0019-ship-one-container.md)) carries
the Diesel CLI and the migrations next to the server, so both steps use the same image.

## Alternatives

- **On start, as before.** No extra step, and the server never runs against an older schema than its own. But any
  start can change the schema, so the server's database user always needs the right to change it.
- **A second binary with the migrations built in**, through `diesel_migrations`. One file to run, with no CLI in the
  image. But it is our own code and one more dependency, for what the CLI already does.

## Consequences

Nothing checks that the migrations were run. On an empty database the server exits with
`relation "users" does not exist`. A column added later is missed only when a query uses it.

On Kubernetes an init container can run the command: there is one server process, and the old one stops before the new
one starts ([0019](0019-ship-one-container.md)).

The released binary of Diesel CLI 2.4.1 is 38 MB and needs glibc and libstdc++. On 2026-12-22 it ran in
`debian:trixie-slim` with only the `migrations` directory beside it, and did nothing when run again. It exits with code
1 if it can't reach the database or a migration fails.
