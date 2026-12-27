# 0046: Let the app reach every file that the host's user can

- Status: Accepted, the access with an API key superseded by [0049](0049-sign-in-with-a-jwt.md)
- Date: 2026-12-25

## Context

A client of the app can list, read, write, and delete files on a host, and create and delete directories
([0045](0045-send-file-contents-as-base64-in-the-json.md)). Which paths these operations reach has to be decided, and
who may use them while sign-in doesn't exist ([0038](0038-api-keys-for-the-first-version.md)).

## Decision

The file operations reach every path that the host's user can, because a prompt will give the app a shell there anyway.
A relative path starts at the folder the host was started in.

Until sign-in exists, an API key gives access to these operations on its user's hosts, as it does to the host list
(0038). It reaches no other user's hosts.

Neither the server nor a host logs the contents of a file.

This must stop before the first production deployment: the file operations then stop accepting API keys, as the host
list does.

## Alternatives

- **Only the folder that the host was started in.** A stolen key would reach less. But a prompt will give the app a
  shell with the rights of the host's user, so the limit would keep the app out of nothing.
- **Offer the file operations only once sign-in exists.** No API key would reach files, but nothing could use the
  operations until then.

## Consequences

This supersedes the part of 0038 that limits a key to the host list.

Every host stores such a key, so whoever reads it on one machine can read, change, and delete files on all machines of
that user. The database holds the key as it is (0038), so the same goes for whoever can read the database or a backup of
it.
