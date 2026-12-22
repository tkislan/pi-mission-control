# 0005: Control sessions from a web UI with password sign-in

- Status: Accepted, partly superseded by [0038](0038-api-keys-for-the-first-version.md) until sign-in exists
- Date: 2026-12-13

## Context

Users need somewhere to follow and steer their sessions. Whoever can send a prompt
effectively has a shell on the paired machine, so the app has to know who is asking.

## Decision

The first client is a web UI served by the app. Users sign in with a username and password
and stay signed in through a cookie, which is `HttpOnly`, `Secure`, and `SameSite`.
Passwords are stored as Argon2id hashes.

The cookie holds a signed JWT with the user's ID, an expiry, the time it was issued, and a
unique token ID. A table of rejected tokens, small enough to cache in memory, comes later.
The token ID is there from the start so that tokens issued before then can be rejected too.

A user sees and controls only their own Pi sessions: the ones that arrived through one of their
API keys, including keys deleted since.

## Alternatives

- **Terminal or mobile client.** Possible later; a web UI reaches every device first.
- **A random session ID looked up in storage.** Can be revoked from the first day, but every
  request needs a lookup, and the table holds every active sign-in instead of only the
  rejected ones.
- **Sign-in through an external provider.** No passwords to store, but every installation
  would have to register with one.

## Consequences

Until the rejection table exists, a stolen token works until it expires, even after its owner
signs out or changes their password. Replacing the signing key is the only way to cut it off,
and that signs everyone out.

The app now needs persistent storage for users and API keys, and a signing key.
