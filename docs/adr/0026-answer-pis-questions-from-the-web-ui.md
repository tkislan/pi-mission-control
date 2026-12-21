# 0026: Answer Pi's questions from the web UI

- Status: Superseded by [dev-host's 0005](https://github.com/tkislan/dev-host/blob/main/docs/adr/0005-run-sessions-through-the-pi-sdk.md)
- Date: 2026-12-13

## Context

A session stands still while Pi waits for an answer, and whoever is away from that machine can't reach
its terminal. [What an extension can do about it](../kb/pi-extension-reach.md) depends on how the question
is asked.

## Decision

When a question opens, the extension sends it to the app as a notification, and the web UI shows it. The
answer goes back as a call. The first answer counts, whether it comes from the web UI or the terminal, and
the question then closes in both.

The first version answers:

- Pi's standard dialogs, by replacing the dialog functions that all extensions share.
- `@juicesharp/rpiv-ask-user-question`, through the events it offers for this.

For a dialog that an extension draws itself, the web UI says that the session is waiting at the terminal.

## Alternatives

- **Our own question tool for the agent.** Works the same everywhere, but doesn't cover questions from
  other extensions, permission prompts above all.
- **Only show that a question is waiting.** Nothing to keep working when Pi changes, but the session stays
  stuck until someone is back at the machine.

## Consequences

Pi doesn't document that its dialog functions can be replaced, so each new Pi version has to be checked.

Answering a permission prompt approves a command, so an answer is as sensitive as a prompt.

Supporting another extension that draws its own dialogs takes code for that extension.
