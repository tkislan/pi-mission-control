# 0054: Fold the agent's steps between two texts into one line

- Status: Accepted, what `/` shows and when it is read superseded by [0055](0055-split-the-web-ui-into-three-panels.md)
- Date: 2026-12-29

## Context

The server lists the Pi sessions of a host and reads their transcripts ([0048](0048-start-and-read-sessions.md)), but
the web UI shows neither. Between two texts, an agent can think and call tools many times. With all of that in full, the
prompts and answers are hard to find, above all on a phone.

The agent's texts are Markdown. [0024](0024-web-ui-libraries.md) chose `comrak` with its default settings, which keep
images from other sites. Loading one could leak what is in the session.

## Decision

The home page lists each host with its sessions. A session has a page of its own at `/hosts/<host>/sessions/<id>`, for
signed-in users ([0051](0051-give-each-page-a-url.md)). Nothing in this URL needs encoding
([0053](0053-limit-host-names.md)).

Prompts, the agent's texts, and errors are always visible. A step is a thought, or a tool call with its result. All
steps between two of the visible parts are one closed line, such as "Thinking, 4 tool calls", with a badge when some
failed. It opens to one closed line for each step, which opens to the step's details.

A page reads its data once, when it opens. Reloading it reads the data again.

`comrak` still leaves out raw HTML. Links and images are written by our own code:

- An image becomes a link to its address, so the page loads nothing from other sites. Inside a link, it is only that
  link's text.
- A link or image with an address that isn't `http` or `https`, such as a path in the repository, becomes plain text.

Tailwind's own typography plugin styles the Markdown. The Tailwind program that `mise.toml` pins contains it, so there
is nothing to install.

`deny.toml` allows two more licenses, each for one crate only: BSD-2-Clause for `comrak`, and Unicode-DFS-2016 for
`finl_unicode`, which `comrak` needs. Like the MIT license, both ask to keep their notice.

## Alternatives

[Other web UIs for Pi](../kb/other-pi-web-uis.md) fold steps too, in different ways.

- **One closed line for each step, without groups.** Less code, but a long session stays long.
- **Folding everything before the last answer.** The shortest page, but it also hides what the agent wrote between its
  steps.

## Consequences

The compressed WebAssembly file of the web UI's release build grows from 525 KB to 744 KB. `comrak` is 154 KB of that
(measured on 2026-12-29 with `gzip -9`).
