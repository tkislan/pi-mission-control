# 0019: Ship one container, configured by environment variables

- Status: Accepted, in debug builds partly superseded by [0037](0037-development-settings-in-debug-builds.md), and comparing `Origin` with `Host` superseded by [0049](0049-sign-in-with-a-jwt.md), except for WebSockets ([0058](0058-open-terminals-from-the-web-ui.md))
- Date: 2026-12-13

## Context

People install the app themselves, next to a Postgres. The sign-in cookie, the API key, and HTTP/2 all
need HTTPS.

## Decision

The app ships as one Docker image holding the server and the built web UI. It speaks plain HTTP and
runs behind a reverse proxy that handles HTTPS. Production is Kubernetes (k3s) with the Traefik that
comes with it.

All settings are environment variables, read once at the start. If a required one is missing or
invalid, the server refuses to start and names it. The key that signs sign-in tokens is one of them
and has no default.

Only one server process runs at a time. Connections to machines and the streams to browsers are held in
its memory.

## Alternatives

- **HTTPS in the app.** One thing less to install, but certificates and their renewal become ours, and
  many people already run a proxy.
- **A settings file.** One more thing to mount into a container, for a handful of values.
- **A signing key generated at the first start and kept in the database.** Nothing to set up, but a
  leaked database would then let someone sign in as anyone, and from there run commands on every
  paired machine.
- **Several server processes.** A prompt could reach a process that doesn't hold the machine's
  connection, so they would have to pass messages to each other.

## Consequences

On Kubernetes the Deployment needs `replicas: 1` and the `Recreate` strategy. The default strategy starts
the new process before it stops the old one.

Updating the app interrupts every connection for a moment. Browsers and machines reconnect and catch up
([0008](0008-sync-session-history.md), [0012](0012-rest-and-sse-for-ui-clients.md)).

The proxy has to pass on the original `Host` header, which the check against requests from other sites
compares with `Origin`.

Traefik 3.8.1, the version in k3s 1.37.3, and Caddy 2.11.9 both do, and both kept an event stream and a
WebSocket open through 200 seconds of silence, with default settings on 2026-12-13.

The signing key has to be at least 32 bytes long. The server must check that itself: `jsonwebtoken`
12 rejects only an empty one.
