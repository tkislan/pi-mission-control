# How other web UIs for Pi show sessions

Read on 2026-12-17 in the source of the two most used web UIs for Pi, without running them:
[agegr/pi-web](https://github.com/agegr/pi-web/tree/135b25098303df225563d5bf00ff4df273a891c5) (8,732 GitHub
stars, 34,167 npm downloads in the last month) and
[jmfederico/pi-web](https://github.com/jmfederico/pi-web/tree/87766bf647c5dbcdde1f8a347261a930079876da) (995
stars, 18,769 downloads). Paths below are in those trees. Pi's own `@earendil-works/pi-web-ui` components are no
longer in Pi's repository and were last published in May 2026.

## How they reach Pi

- **Both run Pi inside their own server** through Pi's SDK, on the machine that holds the session files, and
  read those files for history. Neither keeps a copy. agegr has one shared password, jmfederico none.
- **Using a session in the terminal at the same time breaks it.** jmfederico's FAQ says messages "can be lost
  or split into a separate file" (`docs/faq.html`). agegr notices only once its copy of the session is idle
  (`docs/agents/sessions.md`).
- **agegr sends Pi's events with the cumulative `partial` removed**, so browsers get only new text, and tests
  that the bytes grow linearly with the length of an answer (`lib/agent-event-wire.ts`,
  `lib/agent-event-wire.test.mjs`). It also drops `turn_*`, `entry_appended`, system messages, and provider
  signatures.
- **jmfederico's browser joins with a snapshot**: history, status, the answer being streamed, and a sequence
  number. It then drops live events numbered at or below that. Each streamed answer has a random ID, and the
  finished message replaces the lines with that ID (`src/server/sessions/piSessionService.ts`,
  `src/client/src/chatTranscript.ts`), the same idea as our [0030](../adr/0030-continue-streamed-answers-after-a-reconnect.md).
- **agegr replays work in progress to a browser that joins**: open dialogs, running tools with their latest
  output, and the answer so far. It does not replay what a browser missed while disconnected; the browser reads
  the history again (`lib/agent-session-wrapper.ts`, `docs/agents/sessions.md`).

## How they show a session

- **A tool call and its result are one card**, matched by tool call ID. jmfederico gives the card a state of
  pending, running, done, or failed; agegr shows how long the call ran. The header shows the tool's name and its `command`, `path`, or `pattern` argument. Any result with
  `details.diff` or `details.patch` shows a diff, whatever the tool. For other tools, plain arguments become
  label and value rows, anything else JSON, and the result's text a preformatted block
  (`src/client/src/chatMessages.ts`, `lib/tool-fields.ts`).
- **The steps of an answer fold away.** jmfederico keeps prompts, answer text, and images visible, and folds
  thinking, tool cards, and compactions between them into one "N events · M tools" line, open only while it is
  the live one (`src/client/src/chatGroups.ts`). agegr shows each turn's last answer and folds what came before
  it into "Process details", found by a longer set of rules (`lib/message-display.ts`).
- **What they leave out:** system messages, `custom` entries, and custom messages stored with `display: false`.
  A custom message that is shown gets a card with a Markdown body, which agegr titles with its `customType`.
- **Thinking** is plain text in agegr, not Markdown, loaded in full only when opened. There a compaction is a
  folded card and a branch summary one line; jmfederico folds both.
- **Images go by URL**, not as base64 inside the transcript: agegr for tool results in history, jmfederico by a
  SHA-256 of the image.
- **Usage:** agegr shows each answer's input, output, cache, and cost. Both show the session's totals and how full
  the context is in a status bar.
- **Session lists** use the session's name, else its first prompt, else its ID, sorted by last activity.
  jmfederico groups them by machine, project, and workspace; agegr by git repository or by date.
- **Each links only its own subagents** to their parent. Other subagent extensions show as a plain tool card.

## What they read besides the session file

- **State that no entry holds:** the model and thinking level, how full the context is
  (`getContextUsage()`), whether a run, a compaction, or a `!` command is going on, the queued steering and
  follow-up messages, and the commands offered for completion (extension commands, prompt templates, skills).
- **Retries and compactions:** agegr shows "attempt 2 of 3" with the error from `auto_retry_start`
  (`hooks/useAgentSession.ts`). Both read `compaction_end` to show a failed compaction, which leaves no entry.
- **Prompts:** both run a few of Pi's built-in commands themselves (`/compact`, `/name`, `/reload`, `/session`,
  `/clone`, and more in each), and `!` and `!!` through `session.executeBash()`. Other text goes to Pi
  unchanged, which expands skills and templates and runs extension commands.
- **Extension statuses and widgets:** agegr shows them in its status bar; jmfederico ignores them.

## Stored data they reshape for display

- **Skills:** a user message that holds an expanded skill (`<skill name=…>`) shows as `/skill:name args` in
  agegr (`lib/slash-display.ts`) and as a folded "Skill" section in jmfederico, which also turns a `read` of a
  `SKILL.md` into a "Loaded skill" line.
- **`bashExecution` messages,** the `!` commands typed in Pi, become a shell card with the command, output, and
  exit code, marked when `!!` kept it from the model.
- **Endings:** an answer with `stopReason` `error` shows its `errorMessage`; agegr also marks `aborted` and
  `length`. Empty and redacted thinking blocks are hidden.
- **Compaction:** the history is the whole branch, including what came before a compaction, with no mark of
  what the model no longer sees.
- **Entries with no row:** `context_edit` and `usage` entries are not shown. Labels appear only in
  jmfederico's tree view.
- **Durations:** agegr takes how long a tool ran from `durationMs` on its result; jmfederico shows none.
- **Sort time:** agegr sorts sessions by the latest user or assistant message (`lib/session-list-scanner.ts`),
  and jmfederico leaves `usage` entries out of a session's modified time.

## Testing, and problems they report

- jmfederico checks that live events and loaded history produce the same transcript
  (`src/client/src/chatTranscript.test.ts`, "matches hydrated history"). Both build their test messages by hand.
- On an iPad, Safari stalled while scrolling when code blocks had a copy button positioned over them; a button
  above the code did not (`docs/chat-behaviors.md` in jmfederico).
- agegr drops streamed text for a browser more than 512 KB behind, until the block ends
  (`lib/agent-event-stream.ts`).
- Their central files run to thousands of lines: jmfederico's session service 6,890, agegr's session hook 2,706.
