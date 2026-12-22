# 0015: Create the first account from environment variables

- Status: Accepted, in debug builds partly superseded by [0037](0037-development-settings-in-debug-builds.md)
- Date: 2026-12-13

## Context

Someone has to be able to sign in to a fresh installation, and there is no user management yet.

## Decision

On start, if the database has no users, the server creates one from
`MISSION_CONTROL_USERNAME` and `MISSION_CONTROL_PASSWORD`. If either is missing, it refuses to
start. Once a user exists, both are ignored. The Postgres container image works the same way.

There is no registration, user management, or OAuth for now.

## Alternatives

- **Open registration.** Whoever reaches a new installation first would own it, and an account
  amounts to a shell on every machine paired with it.
- **A command on the server.** Works, but adds a manual step to every container deployment.

## Consequences

Changing the variables later doesn't change the password. Until user management exists, that
takes a change in the database.

The password stays readable in the container's configuration unless it is removed after the
first start.
