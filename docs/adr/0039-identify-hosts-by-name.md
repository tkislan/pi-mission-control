# 0039: Identify a host by its name, and refuse a second connection with it

- Status: Accepted
- Date: 2026-12-22

## Context

The app has to list a user's machines, including those that aren't connected. Several machines can share one API key,
so the key doesn't say which of them is connecting ([0004](0004-api-key-pairing.md)).
[0033](0033-route-sessions-to-the-host.md) limits Postgres to users, sign-ins, and API keys.

## Decision

A host is identified by its name within its user's account. Its first message is a `register` notification with that
name and the machine's hostname, which is only shown.

Postgres keeps the name and the latest hostname of every host that has ever connected.

Whether a host is online isn't stored. It is online while its connection is open, which the server knows from memory.
The server pings a host that sends nothing, and ends the connection after 60 seconds of silence.

A second connection with the name of a host that is online is refused, and the first one stays. The server closes it
with code 1008 and a reason, which the host logs.

## Alternatives

- **Let the new connection replace the old one.** A host whose network failed gets back in at once. But two machines
  given the same name by mistake would keep disconnecting each other.
- **Identify a host by its hostname.** Two machines can have the same one, and a recreated cloud machine often gets a
  new one.
- **Store whether a host is online.** The stored state would be wrong after the server crashes. Memory is enough,
  because only one server process runs ([0019](0019-ship-one-container.md)).

## Consequences

A host whose network failed can be refused for up to 60 seconds, until the server ends its old connection. It has to
keep trying.

A host that gets a new name is listed as a new host, and the old name stays in the list as offline. Nothing renames or
removes a host yet.
