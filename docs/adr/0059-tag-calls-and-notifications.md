# 0059: Tag what the server sends as a call or a notification

- Status: Accepted
- Date: 2027-01-01

## Context

The server used to send a host one notification, `registered`, before any call. With terminals
([0058](0058-open-terminals-from-the-web-ui.md)), calls and notifications arrive mixed.

In JSON-RPC ([0007](0007-json-rpc-over-the-websocket.md)), they differ only in the `id`: a call has one. The schemas allow
further fields, so a notification with an `id` passes as a valid one, and the host would carry it out without the answer
that a call gets.

## Decision

Everything that the server sends to a host has a `type`, `"call"` or `"notification"`. The host goes by it alone to tell
them apart. Only a call has an `id`, and only a call is answered.

Both are in one schema, `server-message.schema.json`. The rest of a message stays JSON-RPC 2.0, which doesn't mention
further fields.

What a host sends has no `type`. A host makes no calls, and its answers have no `method`.

## Alternatives

- **Go by the `id`, and check it before anything else.** One line in the host. But the rule would only be in its code, and
  the schemas would still accept a message that is both.
- **Schemas that forbid an `id` in a notification.** This keeps to JSON-RPC alone. But each of the five notifications would
  need it, and a new one could miss it.

## Consequences

A host needs the `type`, so it can't work with a server from before this change.
