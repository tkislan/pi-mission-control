# What a Pi extension can and can't do for a remote user

Read from the documentation and type declarations in `@earendil-works/pi-coding-agent` 1.10.0 on
2026-12-13, not tried, unless a line says otherwise.

- **It exists only inside a running Pi.** It can't start Pi, so a machine where Pi isn't running
  can't be given a new session or a prompt.
- **Any event handler can** send a message, with images if needed, abort, compact, and change the
  model or thinking level.
- **Only a command handler can** start, fork, or switch sessions and move between branches; called
  from an event handler, those can deadlock. `pi.sendUserMessage()` runs an extension's own command
  when given `expandPromptTemplates: true`.
- **It can see that a dialog is open, but not answer it.** When another extension asks a question,
  such as permission to run a command, `ui_prompt_start` carries only the dialog's kind and title.
  The session waits until someone answers at the terminal. A similar project
  [answers remotely](https://github.com/zerray/pi-remote-control/blob/main/docs/adr/0040-answer-extension-ui-prompts-remotely.md)
  by wrapping `ctx.ui`, which isn't a documented API.
- **`agent_settled` means the agent is done.** After `agent_end`, Pi may still retry, compact, or
  continue with queued messages.
