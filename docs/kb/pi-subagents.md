# How Pi's subagents reach the app

Observed on 2026-12-15 in Pi 1.10.0, with [a fake model](pi-with-a-fake-model.md), Pi's example
`examples/extensions/subagent` from the npm package, and an extension that wrote down what it saw. One
subagent ran alone and two in parallel, each with a shell command.

- **Pi has no subagents of its own.** An extension adds them. The example runs each one as
  `pi --mode json -p --no-session` and reads the messages it prints.
- **A finished subagent's transcript is stored in the parent session.** The tool result entry of the
  `subagent` call holds every user, assistant, and tool result message of each subagent, under
  `details.results[].messages`. Syncing the parent syncs them, and no other session file exists.
- **A running subagent shows up as tool output.** The parent gets a `tool_execution_update` for the
  `subagent` call when a subagent starts, finishes a message, or ends. Each update holds all messages so far of
  all subagents in that call, so it repeats everything the one before it held. Text isn't streamed piece by piece.
- **The subagent process loads the same extensions as the parent**, from the same agent directory. There, each
  extension sees a session of its own with a new ID, nothing that links it to the parent, and no session file.
  [pi-remote-control](https://github.com/tkislan/pi-remote-control) keeps such sessions from connecting.
- **`details` belongs to the extension that runs the subagent.** Another subagent extension can store a different
  shape, or nothing. Subagents that run inside the parent's process through Pi's SDK weren't tried.
