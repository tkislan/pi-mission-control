# Testing the web UI in a browser

Tried on 2026-12-23 with Dioxus 0.7.10, Tailwind 4.1.5 and 4.3.5, daisyUI 5.8.3, and the image
`selenium/standalone-chromium:156.0-20261212`. [0042](../adr/0042-test-the-web-ui-in-a-browser.md) is the decision.

## Screenshots

- **A page isn't finished when it has loaded.** Dioxus adds the stylesheet afterwards, and that starts daisyUI's
  transitions. A screenshot taken too early showed a card's outline half faded. The tests wait for the stylesheet, end
  the transitions, and take screenshots until two in a row are the same. That gave 60 of 60 identical files, also in a
  new container.
- **Setting `transition-duration` to 0 doesn't end a transition that is already running.** `playwright-rs` 0.22 does
  only that, and writes a missing baseline and passes, in CI too.
- **A page with an endless animation can't be compared yet.** `Animation.finish()` throws for daisyUI's `skeleton`. Its
  `loading` spinner is an animated picture that `finish()` doesn't reach, so the test gives up after 10 seconds.
- **Only the visible part of a page is compared.** A paragraph added below it went unnoticed.
- **Switching the emulated screen from desktop to phone scrolls the page back to its top.** Going from one phone size to
  a larger one kept a page at its end (observed on 2026-12-29 in Chromium 156).
- **Blitz 0.3.0-beta.8 can't draw daisyUI.** From the same HTML and CSS as Chromium it left out card borders, badges,
  chat bubbles, and button colors.

## The browser's container

- **It has no health check**, so without the one in `compose.yaml`, `docker compose up --wait` returned before the
  browser took connections.
- **It runs one session at a time by default, and keeps an abandoned one for 5 minutes.** After an interrupted run, the
  next one failed with `error sending request` when `thirtyfour` gave up after 2 minutes.
- **It can't reach a server on `127.0.0.1`.** The tests listen on every address, and the browser uses
  `host.docker.internal`.
- **Chromium treats `http://host.docker.internal:<port>` as insecure.** It drops a `Secure` cookie from there and sends
  no `Sec-Fetch-Site`, so signing in fails ([0049](../adr/0049-sign-in-with-a-jwt.md)). With the argument
  `--unsafely-treat-insecure-origin-as-secure=<origin>` it keeps the cookie and sends the header, as it does without the
  argument at `http://localhost:<port>` (observed on 2026-12-27 with a server that recorded both).

## Dioxus

- **`option_asset!` hides a missing file.** Without the stylesheet, the app built and had no styles. It still had
  none after `mise run css`, because Cargo didn't know to compile it again. `asset!` stops the build instead.
- **`dx build --example` compiles development dependencies for the browser**, so those that can't run there are limited
  to other targets in `crates/ui/Cargo.toml`.
- **`dx build` hides Tailwind's errors.** When its own Tailwind couldn't find daisyUI, it reported success and built an
  app without styles.
- **`dx fmt --check` rewrites the files it checks**, although its help says it only prints a diff. With `--file`, it also
  exits with 0 (observed on 2026-12-30 with the Dioxus CLI 0.7.10).
- **The router's `Routable` derive ([0051](../adr/0051-give-each-page-a-url.md)) doesn't fit this workspace's Clippy
  settings in two cases** (observed on 2026-12-28 with `dioxus-router-macro` 0.7.10 and Rust 1.100.1):
  - For a route or redirect with a `String` in its path, including `Vec<String>`, it generates code that fails with
    `unreachable_code`. An attribute on the enum doesn't reach that code, but one on the enum's module does.
  - Its documentation asks for variants with braces, such as `Home {}`, which `empty_enum_variants_with_brackets`
    refuses. Variants without braces work.
- **`Link` panics in a debug build when no router is above it**, so the gallery needs a router too. In a release build,
  it logs an error and shows nothing (the panic observed on 2026-12-29 with `dioxus-router` 0.7.10, the rest read in its
  `components/link.rs`).
- **A router removes a query that its route doesn't declare.** When it starts, it writes the URL again from the route it
  matched: `/?home-page` became `/` with the route `/`, and `/stories?home-page` stayed with `/stories?:..story`
  (observed on 2026-12-29 with `dioxus-router` 0.7.10).
- **`onmounted` can run before the stylesheet has loaded.** `dioxus-web` 0.7.10 adds the stylesheet's link to the page
  only after the first render, and nothing waits for it to load (read in its `document.rs` and `mutations.rs`). A page
  that scrolled to its end in `onmounted` stopped 188 px above it, because it grew when the styles arrived (observed on
  2026-12-29 in Chromium 156). `Styles` therefore shows its children only once the stylesheet has loaded or failed to.
- **A route's component stays when only its parameters change, and `use_resource` keeps the old value until the new one
  arrives.** Going back from one session to another therefore showed the old transcript under the new URL. The
  resource's `state()` tells whether its value is current (observed on 2026-12-29 with Dioxus 0.7.10).
- **[`dioxus-test`](https://github.com/DioxusLabs/dioxus-test), by the Dioxus team, tests components without a
  browser**, but needs Dioxus 0.8, isn't on crates.io yet, and takes no screenshots.
