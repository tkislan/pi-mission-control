# 0060: Show a host's files in the right panel, with CodeMirror

- Status: Accepted, partly superseded by [0062](0062-show-terminals-in-the-right-panel.md) (the two tabs, and the values of `right`)
- Date: 2027-01-01

## Context

The server lists folders and reads files on a host ([0045](0045-send-file-contents-as-base64-in-the-json.md)), but the
web UI doesn't show them. Someone who follows a session wants to look at a file without losing sight of the session.
The right panel of [0055](0055-split-the-web-ui-into-three-panels.md) has little in it: a git branch and a commit.

Editing files is planned as the next step, so what shows a file has to be able to edit it too.

## Decision

The right panel has two tabs, **Details** and **Files**. **Files** shows the folder that the session's host was started
in as a tree. A file opens in the same panel, beside the tree, and the session stays visible in the middle.

When a file opens in a panel narrower than 640 pixels, the panel grows to that width, as far as the minimum widths of
0055 leave room. If the panel has less than 512 pixels, as on a phone held upright, the file covers the tree. A button
above the file shows or hides the tree at any width.

The query of the URL says which tab and which file are open:

| Part | Meaning |
|---|---|
| `right=details` | The right panel is open and shows **Details** |
| `right=files` | The right panel is open and shows **Files** |
| `files_file=src/main.rs` | **Files** has this file open |

Without `right`, the right panel is hidden, whatever the width of the window. Its button opens it with **Details**.
`right=open` and `right=closed` no longer exist, and are ignored like every unknown part.

Every part that belongs to **Files** starts with `files_`. Hiding the panel removes `right` and these parts, also when
the web UI hides it because a narrow window has no room for both side panels. A hidden panel therefore reads nothing
from the host. After the button that hides the panel, the Back button leads back to the file.

`files_file` is always the last part, and everything after `files_file=` is the path. The router decodes the query
before our code sees it, so a `&` in a file's name looks like the start of another part
([what was observed](../kb/ui-testing.md#dioxus)). Every byte of the path except ASCII letters, digits, `/`, `.`, `-`
and `_` is percent-encoded. The router and the browser would each encode only some of the others. The link would then
differ from the browser's URL, and every click on the open file would add a step to the browser's history.

Another session of the same host keeps the open file. A session of another host keeps the tab and closes the file.

[CodeMirror 6](https://codemirror.net) shows the file, with line numbers and with colors for 12 languages.
[esbuild](https://esbuild.github.io) bundles it with all languages into one file. The web UI loads that file only when
someone opens a file.

## Alternatives

The editors were measured on 2027-01-01: their size with `gzip -9`, and the time for typing one letter in Chromium, in
TypeScript files of 120 KB and of 2 MiB.

| Editor | Compressed | Per letter | Against it |
|---|---|---|---|
| CodeMirror 6, 12 languages (chosen) | 284 KB | 17 / 20 ms | One maintainer, and has to be bundled |
| [Ace](https://github.com/ajaxorg/ace), 4 languages | 161 KB | 16 / 17 ms | Its own touch menu instead of the system's, and an [open bug](https://github.com/ajaxorg/ace/issues/6025): on a zoomed page on an iPhone, the text scrolls away while typing |
| [Monaco](https://github.com/microsoft/monaco-editor) | 1.2 MB | 17 / 18 ms | Its README says that it doesn't support mobile browsers |
| [`prism-code-editor`](https://github.com/jonpyt/prism-code-editor), only TypeScript | 5 KB | 97 / 1,988 ms | Slow with large files, and almost all by one person |
| [CodeJar](https://github.com/antonmedv/codejar) with highlight.js | 61 KB | 146 / 2,683 ms | Slow with large files, and no line numbers |
| [`dioxus-code-editor`](https://crates.io/crates/dioxus-code-editor) 0.1 | About 2 MB | Not measured | Started in May 2026, and needs clang to build |

- **Showing the right panel by default from 1280 pixels, as in 0055.** The branch and the commit would be visible without
  a click. But hiding the panel there then needs a value of its own, `right=closed`.
- **Keeping the open file in the URL while the panel is hidden.** Showing the panel would lead back to the file in one
  step. But the hidden panel would have to stay on **Files** for that, and a reload would read a file that nobody sees.
  With one of 2 MiB and a connection of 10 Mbit/s to the host, the session appeared about 3 seconds later in 6 of 30
  loads (measured on 2027-01-01).
- **One file for each language, loaded when it is needed.** esbuild can split its output, but the Dioxus CLI bundles
  each part again, which made the download larger instead of smaller
  ([what was measured](../kb/ui-testing.md#dioxus)).

## Consequences

This supersedes three parts of 0055: the values of `right`, when the right panel is open, and what it shows. On a wide
window, the branch and the commit of the session's host are now one click away.

Files can only be read for now, and only text of up to 2 MiB, the limit of 0045. The tree shows only the folder that the
host was started in and what is below it, although the server reaches every file of the host's user
([0046](0046-reach-every-file-of-the-hosts-user.md)). It hides nothing, so `.git` and `node_modules` are in it too.

Neither the tree nor the open file updates by itself while the agent works. Opening a folder or a file reads it again.

A link to a page also carries the path of the open file.

`crates/ui` doesn't compile until `mise run editor` has run, as with `mise run css`
([0043](0043-update-dependencies-with-renovate.md)). Building the web UI now needs Node and npm, which only the server's
tests needed before ([0047](0047-test-against-the-real-dev-host.md)). Renovate updates the npm packages.

CodeMirror depends on [one maintainer](https://discuss.codemirror.net/t/codemirrors-migration-to-forgejo/9706), who
moved it from GitHub to [a server of their own](https://code.haverbeke.berlin/codemirror/dev) in April 2026. Its
packages still come from npm, under the MIT license. Its website expects whoever uses it commercially to help fund it,
but says that this is no legal duty (looked up on 2027-01-01).

None of this was tried in Safari, which iPhones and iPads use.
