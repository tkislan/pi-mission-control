# How Pi's sessions behave

Observed on 2026-12-14 in Pi 1.10.0, with [a fake model](https://github.com/tkislan/dev-host/blob/main/docs/kb/pi-with-a-fake-model.md) and an extension that wrote
down what it saw.

- **An extension sees exactly what Pi stores.** Every entry from `ctx.sessionManager.getEntries()`, written
  with `JSON.stringify`, matched the line in Pi's session file byte for byte.
- **Streamed pieces are never stored.** Pi writes one entry when a message is finished, equal to the message in
  `message_end`. The streamed text adds up to the text of that entry, also when the answer was aborted halfway. The
  pieces carry no entry ID. If another extension replaces the message in its `message_end` handler, the entry
  differs from what was streamed.
- **Link a streamed answer to its entry inside the extension.** The entry is the first assistant entry added after
  `message_end`. That matched `messageEntryId` in `turn_end` for all 15 answers tried, including failed, retried,
  aborted, and replaced ones. `turn_end` itself comes only after the answer's tools have finished. Two other ways
  failed: the message's `timestamp` changes when an answer is aborted, and the message object isn't the stored one
  when an extension loaded earlier replaced it. `responseId` is optional. Running tools have `toolCallId`, which
  is also in the stored result.
- **Sessions from before the extension was installed look the same.** One made without it and opened with it later
  gave the same entries as its file, with the same fields as one followed live.
- **The current position isn't saved.** After going back to an earlier entry and closing Pi, the reopened session
  continued from its last entry.
- **Two processes can have one session open.** Both append to the same file, and neither sees the other's entries
  until it reopens the session. A new entry follows the last one that its process knows. After both have written, the
  reopened session therefore has only the branch of the last writer (tried with two `SessionManager`s of Pi 1.12.0 on
  2026-12-30).
- **A chosen session ID repeats.** `--session-id main` gave the same ID in two directories, after deleting the
  session, and on every run with `--no-session`. The start time in the header differed each time, and stayed the
  same when a session was continued.
- **Tool call IDs can repeat within a session.** Pi stores the ID that the model's server sends. vLLM and SGLang number
  the calls of Kimi models by counting those in the request, so a number comes back after a compaction or an interrupted
  answer. An OpenAI-compatible server that sends no IDs leaves them empty. The results of an answer come before the next
  answer, in the order of its calls, even when a later call finishes first (observed in Pi 1.12.0 on 2026-12-29 with a
  server that numbered calls like SGLang and one that sent no IDs, and on 2026-12-30 by running its agent loop with two
  calls without IDs; also read in the source of vLLM and SGLang).
- **A clone keeps entry IDs.** It gets a new session ID, and its header names the original file as `parentSession`.
- **Every session stores its system prompt and tool list.** They are `message` entries with role `system`: the first
  request stores every prompt section and tool declaration, 5.6 KB with the fake model and no skills or context
  files, and later changes store only what changed. Pi's
  [session format](https://pi.dev/docs/latest/session-format) describes them. A compaction entry carries a copy as
  `systemMessage`.
- **Each streamed piece carries both the new text and the whole message so far.** `message_update` has the new
  text as `assistantMessageEvent.delta` and the message so far as `assistantMessageEvent.partial` and `message`. A
  block's `text_end`, `thinking_end` or `toolcall_end` carries the whole block.
- **An idle session keeps getting entries.** By default Pi refreshes the prompt cache for up to 30 minutes after a
  run and stores each refresh as a `usage` entry of kind `cache_warm` (`cacheWarming` in Pi's
  [settings](https://pi.dev/docs/latest/settings)). Extensions can add `usage` entries too.
- **Pi's totals count every branch.** `getSessionStats()` in Pi's source adds up the usage of assistant and tool
  result messages, `usage` entries, compactions and branch summaries, across all entries in the file.
- **How full the context is can't be read from the file.** It needs the model's context window, which no entry
  holds. An extension gets it from `ctx.getContextUsage()`.
- **`turn_end` carries the model's whole context.** With one image in the session, a single event was 2.7 MB, so
  forward selected fields instead of the event.
