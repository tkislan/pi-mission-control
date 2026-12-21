# What a Pi extension can and can't do for a remote user

Read from the documentation, type declarations, and source of `@earendil-works/pi-coding-agent` 1.10.0 on
2026-12-13, 2026-12-17 and 2026-12-18. Only the section on questions was also tried.

- **It exists only inside a running Pi.** A machine where Pi isn't running can't be given a new
  session or a prompt. Another program on that machine could start one without a terminal, with
  `pi --mode rpc`.
- **Any event handler can** send a message, with images if needed, abort, compact, and change the
  model or thinking level.
- **Only a command handler can** start, fork, or switch sessions and move between branches; called
  from an event handler, those can deadlock. `pi.sendUserMessage()` runs an extension's own command
  when given `expandPromptTemplates: true`.
- **Pi's own commands run only when typed.** `/compact`, `/model`, `/name`, `/tree` and the other built-in
  commands are handled by Pi's terminal UI. Text from `pi.sendUserMessage()` reaches the model as is, except that
  `expandPromptTemplates: true` runs extension commands and expands skills and prompt templates, and not even that
  when the message is queued with `deliverAs`. Both web UIs in [other-pi-web-uis.md](other-pi-web-uis.md)
  implement a few built-in commands themselves. `pi.getCommands()` lists the extension commands, templates, and
  skills.
- **A `!` command can't be run as if typed.** An extension can intercept one with `user_bash`, and run programs
  with `pi.exec()`, but nothing records a run as a `bashExecution` message.
- **An extension isn't told about retries or queued messages.** Its events include `agent_start`,
  `agent_settled`, compaction (`session_before_compact`, `session_compact`, `session_compact_failed`), tree
  navigation (`session_tree`), and dialogs (`ui_prompt_start`, `ui_prompt_end`), but nothing like the
  `auto_retry_*` and `queue_update` events that Pi's [JSON mode](https://pi.dev/docs/latest/json) prints.
  `ctx.isIdle()` and `ctx.hasPendingMessages()` give the current state.
- **Pi's RPC mode documents what a remote client needs.** Its [commands](https://pi.dev/docs/latest/rpc-commands),
  [events](https://pi.dev/docs/latest/json), and [dialogs, notifications and statuses](https://pi.dev/docs/latest/rpc-extension-ui)
  are the shapes both web UIs in [other-pi-web-uis.md](other-pi-web-uis.md) work with. The package exports their types
  (`RpcCommand`, `RpcResponse`, `RpcSessionState`, `RpcExtensionUIRequest`, `RpcExtensionUIResponse`,
  `JsonAgentSessionEvent`), but not `toJsonEvent()`, which removes the message so far from `message_update`.
- **An extension can carry out most of those commands.** Prompts, steering and follow-ups through
  `pi.sendUserMessage()`; stop through `ctx.abort()`, which also cancels a retry and a compaction; the model and
  thinking level through `ctx.modelRegistry`, `pi.setModel()`, `pi.setThinkingLevel()`, and
  `getSupportedThinkingLevels()` from `@earendil-works/pi-ai`; `ctx.compact()`; `pi.setSessionName()`;
  `pi.getCommands()`. A command handler adds new sessions, forks, clones (`ctx.fork(id, { position: "at" })`),
  switching sessions, and moving in the tree. Not possible: `bash`, changing Pi's own queue (`clear_queue` and the
  queue modes), and turning auto-compaction or auto-retry off.
- **It can list every session on the machine.** `SessionManager.listAll()` returns each session file's path, ID,
  start time, name, and parent.
- **`agent_settled` means the agent is done.** After `agent_end`, Pi may still retry, compact, or
  continue with queued messages.

## Answering questions

Pi has no question tool and no permission prompts of its own; extensions add both. While one waits,
the session stands still. Pi announces it with `ui_prompt_start`, which carries only the dialog's kind
and title, and offers no way to answer.

Tried on 2026-12-13 in Pi 1.10.0's terminal UI, with a fake model and a second extension that
answered as if from the web:

| How the question is asked | Can it be answered remotely? |
|---|---|
| `ctx.ui.select()`, used by Pi's example permission gate | Yes. All extensions share one `ctx.ui` object, so ours can replace the function, pass the question on, and take whichever answer comes first. The `signal` option closes the dialog in the terminal. Pi doesn't document that the object can be changed. |
| [`@juicesharp/rpiv-ask-user-question`](https://www.npmjs.com/package/@juicesharp/rpiv-ask-user-question) 2.16.0, the most downloaded question tool | Yes. It announces questions as `rpiv:ask-user:prompt` on `pi.events` and takes answers as `rpiv:ask-user:answer`, a contract it promises to keep stable. |
| `ctx.ui.custom()`, where an extension draws its own dialog | No. There is nothing to read the question from, only the `ui_prompt_start` event with the kind `custom`. |

In both working cases the model received the remote answer, and an answer typed at the terminal first
still counted.

`confirm()` and `input()` take the same `signal` and weren't tried. `editor()` takes none, so its
dialog would stay open in the terminal. A
[similar project](https://github.com/zerray/pi-remote-control/blob/main/docs/adr/0040-answer-extension-ui-prompts-remotely.md)
handles all four this way.

What a program that starts Pi itself can do instead is in dev-host's
[notes on running Pi from a host](https://github.com/tkislan/dev-host/blob/main/docs/kb/pi-sdk.md).
