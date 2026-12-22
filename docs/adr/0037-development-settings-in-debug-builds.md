# 0037: Build development settings into debug builds, and require variables in release builds

- Status: Accepted
- Date: 2026-12-22

## Context

[0019](0019-ship-one-container.md) has the server refuse to start when a required variable is missing, and
[0015](0015-first-account-from-environment-variables.md) does the same for the first account. That is right in
production, but it also made every developer and every agent export variables before `cargo run` or `cargo test` worked.

Rust has no counterpart to Node's `NODE_ENV`, so the server needs its own way to tell development from production.

## Decision

The build type decides, through Rust's `debug_assertions`:

- **A debug build**, which `cargo run` and `cargo test` make, has a development value for `DATABASE_URL`,
  `MISSION_CONTROL_USERNAME`, and `MISSION_CONTROL_PASSWORD`. A variable that is set wins over its development value.
- **A release build**, made with `--release`, doesn't contain those values. A missing variable stops the server, as 0015
  and 0019 say. Production always runs a release build.

In both, a variable whose value isn't valid UTF-8 stops the server with an error that names it. It never falls back to a
development value. This includes the username and password once a user exists, which 0015 otherwise ignores.

A setting added later gets a development value in the same place, `development_value` in
`crates/server/src/settings.rs`.

## Alternatives

- **A variable such as `MISSION_CONTROL_ENV`, meaning development when it isn't set.** This is how
  [Loco](https://github.com/loco-rs/loco/blob/master/src/environment.rs) works, and npm libraries that read `NODE_ENV`.
  Leaving it out in production could create an account whose password is in this public repository, and an account can
  run commands on every machine paired with it.
- **The same variable, meaning production when it isn't set**, as in
  [ASP.NET Core](https://learn.microsoft.com/en-us/aspnet/core/fundamentals/environments). Safe, but development
  then needs a second mechanism to set it, such as `[env]` in `.cargo/config.toml`.

## Consequences

Running a release build on a developer's machine needs the three variables.

`debug_assertions` follows the Cargo profile. Turning it on for the release profile would put the development password
into production, so no build configuration may do that.

[Rocket](https://rocket.rs/guide/v0.5/configuration/) picks its default configuration the same way.
