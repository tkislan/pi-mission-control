# 0038: Generate one API key with the first account, and store it as it is

- Status: Accepted, what a key gives access to superseded by [0046](0046-reach-every-file-of-the-hosts-user.md), and then by [0049](0049-sign-in-with-a-jwt.md)
- Date: 2026-12-22

## Context

[0004](0004-api-key-pairing.md) has users create their API keys in the web UI, which shows each key once, and the
server stores only a hash. The web UI and its sign-in don't exist yet, but a host already needs a key to connect, and
someone has to be able to see whether it did.

## Decision

The server generates one API key when it creates the first account, in the same transaction. A database that already
has a user gets none. The key is 32 random bytes, written as 64 hex characters.

The key is stored as it is, not as a hash, so that it can be read from the `api_keys` table. `AGENTS.md` has the
command. The log says only that a key was created and which table holds it.

Until sign-in exists, an API key also gives access to its user's host list, `GET /api/hosts`.

Before the first production deployment, keys are stored as hashes, and the host list stops accepting them. Names, and
creating, listing, and deleting keys, come with the web UI, as 0004 describes.

## Alternatives

- **Store only the hash now.** The key would have to be shown once, and the log is the only place to show it. Keys
  never go there ([0023](0023-server-libraries.md)).
- **Read the key from an environment variable**, like the first account's password. One more setting, and nothing makes
  sure that a key someone chose is random, which a plain hash relies on (0004).

## Consequences

Whoever can read the database or a backup of it can connect as a host and read the host list.

Hashing the keys later doesn't have to change them: on Postgres 18.7, the built-in `sha256` turned a stored key into
the hash that `sha256sum` gives.
