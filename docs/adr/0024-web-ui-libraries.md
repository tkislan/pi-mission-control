# 0024: Build the web UI's parts from daisyUI, comrak, and gloo-net

- Status: Accepted, the place of the daisyUI file superseded by [0043](0043-update-dependencies-with-renovate.md), and `comrak`'s default settings by [0054](0054-fold-the-agents-steps.md)
- Date: 2026-12-13

## Context

The web UI needs buttons, dialogs, and lists that look right, a way to show the Markdown that agents
write, and access to the server's API and live updates.

## Decision

- **[daisyUI](https://daisyui.com)** for looks, as a plugin for Tailwind
  ([0021](0021-style-the-web-ui-with-tailwind.md)). It is one file kept in this repository. Dialogs and
  menus use the browser's own elements.
- **[`comrak`](https://github.com/kivikakk/comrak)** for Markdown, with its default settings, which leave
  out raw HTML and `javascript:` links. Code isn't highlighted at first.
- **[`gloo-net`](https://crates.io/crates/gloo-net)** for requests and live updates.

## Alternatives

All tried on 2026-12-13, except the last.

- **[`pulldown-cmark`](https://crates.io/crates/pulldown-cmark) for Markdown.** 58 KB smaller when
  compressed, but it passed `<script>` and `javascript:` links through, so keeping the page safe would
  depend on our own filter.
- **[`markdown`](https://crates.io/crates/markdown).** Safe by default too, but took 110 ms for 100 KB of
  text, against 5 ms for `comrak`.
- **`reqwest` for requests.** Larger, and can't follow server-sent events in a browser.
- **[Dioxus's own components](https://github.com/DioxusLabs/dioxus-components).** They bring behavior as
  well as looks, but the version for Dioxus 0.7 is only available from a side branch, and they come with
  their own CSS instead of Tailwind.

## Consequences

The Dioxus CLI builds daisyUI's styles without Node. All of them come to 48 KB compressed, and unused
components can be left out.

Nothing updates the daisyUI file automatically.

`comrak` keeps images that point to other sites. Loading one tells that site the page was opened, and
text an agent copied from somewhere could use the address to leak what is in the session. The page has
to forbid images from other sites.
