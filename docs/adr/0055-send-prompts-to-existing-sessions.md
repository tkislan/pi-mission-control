# 0055: Send prompts to existing sessions, and queue them while the agent works

- Status: Accepted
- Date: 2026-12-30

## Context

The app starts a Pi session with a prompt and reads its transcript ([0048](0048-start-and-read-sessions.md)), but can't
send the session another prompt. When someone wants to, the agent may still be working, or its run may have ended.

## Decision

`POST /api/hosts/{name}/sessions/{id}/prompt` makes the call `sendPrompt`, with the same body as the request that
starts a session. The app answers 204 once Pi has queued the prompt or started a run with it.

A prompt for a working agent waits until the agent has finished, and then runs as its next task. Until then, it is in
`queued` of the session's transcript. If the run has ended, the prompt continues the session under the same ID.

The queue is Pi's own, and only in memory. A host that stops drops it, in line with
[0022](0022-refuse-undeliverable-prompts.md), which keeps no prompt for a machine that comes back later.

A prompt carries no ID from the client and is never sent again automatically, as 0048 decided for the prompt that starts
a session. After a 504, or a 503 because the host disconnected during the call, the client reads the session. A prompt
in its entries or in `queued` has arrived. One that is in neither can still arrive later, unless the host itself gave up
on it. The host does so when it has waited 50 seconds for a session that is starting or ending, and the 504 then has its
message, which says that the prompt wasn't sent.

Every session in the list can be continued, also one that was started in a terminal, because the host can't tell them
apart.

## Alternatives

- **Steering.** The message would reach the agent in the middle of its task, so a correction wouldn't have to wait. The
  user chose waiting.
- **Let each request choose between steering and waiting.** Both would be possible, but the user decided against it.
- **A queue of the host's own.** It would give prompts more guarantees when Pi's extensions intervene, for more code.
  The user chose to use Pi as it is, as someone at Pi's CLI does.
- **An ID from the client for each prompt,** as 0022 has it. The host would run each ID once, so sending a prompt again
  would be safe. But the messages would need another field, and the host would have to remember the IDs.

## Consequences

This supersedes what 0048 left of the IDs in 0022. Sending a prompt again after a failed call can run it twice.

It also supersedes the part of [0032](0032-run-sessions-in-a-host-program.md) and 0048 that keeps the app from
controlling sessions started in a terminal. If such a session is still open in a terminal, both programs write to its
file ([how Pi's sessions behave](../kb/pi-sessions.md)). The host reads the file again for each run, but the terminal
doesn't see the app's messages. When someone types there again, Pi continues from the last message that the terminal
knows, and the transcript no longer has the app's prompt and its answer.
