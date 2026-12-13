# What a Pi extension can and can't do for a remote user

Read from the documentation and type declarations in `@earendil-works/pi-coding-agent` 1.10.0 on
2026-12-13. Only the section on questions was also tried.

- **It exists only inside a running Pi.** A machine where Pi isn't running can't be given a new
  session or a prompt. Another program on that machine could start one without a terminal, with
  `pi --mode rpc`.
- **Any event handler can** send a message, with images if needed, abort, compact, and change the
  model or thinking level.
- **Only a command handler can** start, fork, or switch sessions and move between branches; called
  from an event handler, those can deadlock. `pi.sendUserMessage()` runs an extension's own command
  when given `expandPromptTemplates: true`.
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
