# 0048: Start a session with a prompt, and read it whole

- Status: Accepted, the access with an API key superseded by [0049](0049-sign-in-with-a-jwt.md), and only reading sessions started in a terminal by [0056](0056-send-prompts-to-existing-sessions.md)
- Date: 2026-12-26

## Context

The server calls a host ([0007](0007-json-rpc-over-the-websocket.md)) only to reach its files
([0046](0046-reach-every-file-of-the-hosts-user.md)). Nothing starts a Pi session there yet, or shows what one did.

[0033](0033-route-sessions-to-the-host.md) describes how a browser follows a session: it reads entries up to a limit,
subscribes to live events, and asks for a snapshot. Starting a session and seeing its result needs less than that.

## Decision

There are three calls, each with a REST endpoint:

| Request | Call | Response |
|---|---|---|
| `POST /api/hosts/{name}/sessions` with a prompt | `startSession` | 201 with the session's ID |
| `GET /api/hosts/{name}/sessions` | `listSessions` | The sessions, the latest activity first |
| `GET /api/hosts/{name}/sessions/{id}` | `readSession` | The transcript, and whether the host is running the session |

The body of the `POST` is a JSON object, and its prompt isn't blank. The app refuses anything else without calling the
host.

The host answers `startSession` when Pi has accepted the prompt, not when the run ends. A session is identified by Pi's
own session ID.

A request to start a session is never retried automatically. After a 504, or a 503 because the host disconnected during
the call, the session may have started or not. The client says so, and the person looks at the list before sending the
prompt again.

A transcript is read whole, and a client that wants the latest state reads it again. It holds the prompts, answers, and
tool results of the session's current branch, without images. Everything else that Pi stores is left out, such as a `!`
command typed in a terminal, a summary of compacted messages, or an attempt that someone left with `/tree`.

The list is what Pi has stored for the folder the host was started in, and the sessions whose prompt Pi has accepted
there but not stored yet. Sessions started in a terminal in that folder are in it, and can be read.

Until sign-in exists, an API key is enough to start, list, and read sessions on its user's hosts, as it is for the file
operations (0046). This must stop before the first production deployment.

Neither the server nor a host logs prompts or transcripts.

## Alternatives

- **Answer `startSession` when the run ends.** One request would be enough to get the result. But a call fails after 60
  seconds ([0045](0045-send-file-contents-as-base64-in-the-json.md)), and a run can take much longer.
- **Have the client make an ID for each start,** as [0022](0022-refuse-undeliverable-prompts.md) has it for every
  prompt. The host would run each ID once, so a retry would be safe. But the messages would need another field, and the
  host would have to remember its starts, for a failure in the short time that a start takes.
- **Build the paging, live events, and snapshots of 0033 first.** A client could show an answer while it is being
  written, but both sides would need all of that before the first prompt could be sent.
- **List only the sessions that the host started.** Terminal sessions would stay out of the app's reach, but the host
  would have to store which sessions are its own to know them after a restart.
- **Put every branch in the transcript.** Nothing would be hidden, but each client would have to tell the current
  branch from the attempts that were left.

## Consequences

This supersedes the part of [0032](0032-run-sessions-in-a-host-program.md) that keeps every session started in a
terminal out of the app's reach. The app can read those in the host's folder, but it can't control them. It shows them
as not running, because the host knows only about its own runs. If Pi's `sessionDir` setting stores them elsewhere, they
aren't in the list.

The paging, live events, and snapshots of 0033 are still to come. Until then a client sees an answer once Pi has stored
it, and every refresh sends the whole transcript again. The host refuses a transcript above 4 MiB, which the app answers
with 413.

This also supersedes [0022](0022-refuse-undeliverable-prompts.md) for the prompt that starts a session: it carries no ID
from the client, so sending it again can run it twice. The list isn't certain right after a 504, because the host may
still carry out a call that has already failed (0045).

Whoever reads the API key on one machine can now run commands on all machines of that user, and read the transcripts
there, which can contain credentials (0033).
