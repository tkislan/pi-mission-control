# 0035: Give the first account no special rights, and require 15 characters in its password

- Status: Accepted, what a username and a password may contain superseded by [0049](0049-sign-in-with-a-jwt.md)
- Date: 2026-12-22

## Context

The server creates the first account from environment variables
([0015](0015-first-account-from-environment-variables.md)). That record doesn't say whether the account is an
administrator, or what counts as an acceptable password. An account can run commands on every machine paired with it,
and nothing limits password guessing yet.

## Decision

Every account has the same rights. The `users` table has no role column.

If the first account's password has fewer than 15 characters, the server refuses to start. 15 is the minimum
[NIST](https://pages.nist.gov/800-63-4/sp800-63b.html) sets for a password used without a second factor. Characters
are counted, not bytes, and nothing else is required of them, except that none is a control character.

The server also refuses to start if the first account's username contains a control character, or starts or ends with
whitespace. Neither value is ever changed. A Kubernetes Secret made from a file keeps the file's trailing newline, which
a sign-in form can't submit, and changing the variable once the account exists changes nothing
([0015](0015-first-account-from-environment-variables.md)).

## Alternatives

- **An `is_admin` column, true for the first account.** Nothing would read it: there is no user management, and a user
  sees only their own sessions ([0005](0005-web-ui-with-password-sign-in.md)).
- **Any password that isn't empty.** Someone trying the app out could start it with a short one, and would then keep
  it, because changing the variable later doesn't change the password.
- **Trimming the values.** The stored password would no longer be the one configured, and a password may legitimately
  start or end with a space.

## Consequences

User management will have to decide who may manage accounts, and add a column for it in a migration.

The length is checked only when the account is created, so an existing account keeps its password if the minimum
changes. The other checks run only then too.
