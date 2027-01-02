# 0051: Give each page of the web UI its own URL with the Dioxus router

- Status: Accepted, the list of pages partly superseded by [0054](0054-fold-the-agents-steps.md), [0055](0055-split-the-web-ui-into-three-panels.md), and [0058](0058-open-terminals-from-the-web-ui.md)
- Date: 2026-12-28

## Context

The web UI showed its login page and its home page at whatever URL the browser opened. The URL didn't say which page was
shown.

## Decision

The web UI uses the router that comes with Dioxus, through the `router` feature of the `dioxus` crate. A page's URL is
an ordinary path:

| Path | Page | Who sees it |
|---|---|---|
| `/login` | The login page | Signed-out users. A signed-in one is redirected to `/`. |
| `/` | The home page | Signed-in users. A signed-out one is redirected to `/login`. |
| Any other | None | Everyone is redirected to `/`, and from there to `/login` when signed out. |

A redirect replaces the browser's history entry, so the Back button doesn't lead into it. Until `GET /api/me`
([0049](0049-sign-in-with-a-jwt.md)) has answered, the web UI shows no page and doesn't redirect.

`deny.toml` allows the license CC0-1.0 for the crate `base16` only. The router's macro needs that crate. The license
asks for nothing in return, and `base16` runs only while compiling, so it isn't part of the built app.

## Alternatives

- **URLs after a `#`, such as `/#/login`.** Whatever serves the web UI would need no fallback for unknown paths. But
  they look worse, and the part after the `#` never reaches the server.
- **Matching paths ourselves, with Dioxus's `history()`.** No new packages, but parsing URLs, links between pages, and
  the Back button would be ours to handle.

## Consequences

Whatever serves the web UI has to answer unknown paths outside `/api/` with `index.html`. Otherwise opening or reloading
`/login` gives a 404. The container of [0019](0019-ship-one-container.md) has to do this too.

The WebAssembly file of the web UI's release build grew from 505 KB to 522 KB (measured on 2026-12-28 with `gzip -9`).
