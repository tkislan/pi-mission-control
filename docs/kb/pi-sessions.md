# How Pi's sessions behave

Observed on 2026-12-14 in Pi 1.10.0, with [a fake model](pi-with-a-fake-model.md) and an extension that wrote
down what it saw.

- **An extension sees exactly what Pi stores.** Every entry from `ctx.sessionManager.getEntries()`, written
  with `JSON.stringify`, matched the line in Pi's session file byte for byte.
- **The current position isn't saved.** After going back to an earlier entry and closing Pi, the reopened session
  continued from its last entry.
- **Two processes can have one session open.** Both append to the same file, and neither sees the other's entries
  until it reopens the session.
- **A chosen session ID repeats.** `--session-id main` gave the same ID in two directories, after deleting the
  session, and on every run with `--no-session`. The start time in the header differed each time, and stayed the
  same when a session was continued.
- **A clone keeps entry IDs.** It gets a new session ID, and its header names the original file as `parentSession`.
- **`turn_end` carries the model's whole context.** With one image in the session, a single event was 2.7 MB, so
  forward selected fields instead of the event.
