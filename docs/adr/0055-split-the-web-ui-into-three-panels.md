# 0055: Split the web UI into three panels

- Status: Accepted, partly superseded by [0058](0058-open-terminals-from-the-web-ui.md) (reading the hosts only once, for the way back from a terminal) and [0060](0060-read-files-in-the-right-panel.md) (the values of `right`, when the right panel is open, and what it shows)
- Date: 2026-12-30

## Context

The web UI showed one thing at a time: the list of hosts with their sessions at `/`, or one session on a page of its own
([0054](0054-fold-the-agents-steps.md)). The way from one session to another led back through the list. The server knows
the git status of each host ([0044](0044-confirm-registration-and-keep-git-status-in-memory.md)), but the web UI didn't
show it.

## Decision

A signed-in user sees up to three panels. The left one lists the hosts with their sessions. The middle one shows the
session's history, or asks to choose a session at `/`. The right one shows details, for now the git branch and commit of
the session's host. Each panel scrolls by itself.

The URL says which side panels are open, in its query: `/hosts/<host>/sessions/<id>?left=closed&right=open`. Both `left`
and `right` can be `open` or `closed`. When one is missing, the width of the window decides:

| Width of the window | Left panel | Right panel |
|---|---|---|
| 1280 pixels or more | Open | Open |
| 768 to 1279 pixels | Open | Closed |
| Less than 768 pixels | Open at `/`, closed at a session | Closed |

The buttons that show and hide a panel change this query. Each change is a step in the browser's history, so the Back
button undoes it.

The components read what the URL says, which is the open session and the panels, from a context that surrounds the
three panels. They open and close a panel through it, and its type, `UrlState`, writes the URLs of their buttons and
links. The router knows the URL too, but its `Route` type belongs to the app, and the gallery of
[0042](0042-test-the-web-ui-in-a-browser.md) has a router of its own. The components would have to take its URL apart
as text.

The left and the right panel are separate components, although much of their code is the same today, because they will
differ more and more. The only components they share are the handle that resizes a panel and the button that shows or
hides one.

From 768 pixels, the panels are next to each other, and dragging the inner edge of a side panel with the mouse or a
finger changes its width. A side panel starts with 256 pixels and never has less than 224. The middle never has less
than 320. The widths aren't in the URL.

Below 768 pixels, a side panel slides over the whole window, so only one panel is visible. When the URL opens both side
panels, the web UI removes `right` from it, and only the left one stays open.

All these sizes are CSS pixels at the browser's default font size.

Dragging is our own code on Dioxus's pointer events, without a new dependency.
[What it has to work around](../kb/ui-testing.md#dioxus) is in the knowledge base.

The screenshot tests ([0042](0042-test-the-web-ui-in-a-browser.md)) also cover the iPad in landscape, because its two
orientations leave different room for the panels. With both side panels open, the middle is at its minimum in portrait,
but not in landscape. The screens are now:

| Screen | Size in CSS pixels |
|---|---|
| iPhone 16 | 393 × 852 |
| iPad 11" of 2025, in portrait | 820 × 1180 |
| iPad 11" of 2025, in landscape | 1180 × 820 |
| MacBook Air 13", at its default scaling | 1470 × 956 |

## Alternatives

All were looked up on 2026-12-30.

- **[`dioxus-shadcn`](https://crates.io/crates/dioxus-shadcn) 0.11.0.** The closest fit, with a component for panels
  that can be resized. But it adds 3 packages, and its sizes are only in percent, so a minimum in pixels would still be
  ours. It uses colors that daisyUI doesn't define. It has been on crates.io since October 2026, and its repository has
  1 star.
- **[`dioxus-workbench`](https://crates.io/crates/dioxus-workbench) 0.1.2, and similar docking crates.** They are for
  tabs and panels that users rearrange. The minimum in `dioxus-workbench` is a fixed 10%, and its repository has 2
  stars.
- **[Dioxus's own components](https://github.com/DioxusLabs/dioxus-components).** Their sidebar can't be resized.
- **CSS `resize`.** No code at all, but it [does nothing on iPhones and iPads](https://caniuse.com/css-resize), and its
  grip is only in the bottom right corner.
- **JavaScript, such as [Split.js](https://github.com/nathancahill/split) or
  [`wa-split-panel`](https://webawesome.com/docs/components/split-panel/).** Not tried. It would change elements that
  Dioxus also writes. Split.js had its last release in January 2022.
- **daisyUI's [`drawer`](https://daisyui.com/components/drawer/).** It slides, but a checkbox holds its state instead of
  the URL, and it can't be resized.

## Consequences

The hosts, their sessions, and their git status are read once, when the web UI opens. Going back to `/` no longer reads
them again, so what changed on a host, such as a new session, appears only after a reload.

A reload resets the widths of the panels, because nothing stores them.

The router shows `/` as `/?`, because the page has a query even when it is empty.

A link to a page also carries which panels the sender had open.
