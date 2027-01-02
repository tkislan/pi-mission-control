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
- **After an emulated screen on which all of a page fits, the page is back at its top.** The same goes for a part that
  scrolls by itself. Otherwise, such a part stayed at its end at every switch between the tests' screens, also when the
  emulated iPad turned. A whole page did so when going from one phone size to a larger one, but a switch from desktop to
  phone left it 900 px above its end (observed on 2026-12-30 in Chromium 156, with the gallery's session and a page of
  plain text).
- **A margin on an element that scrolls makes it lose its place when the window changes its size.** With a margin from
  768 pixels on the page of a session, one that was open at its end was at its top after the switch to the iPhone's
  size. The same gap as padding on its parent kept it at its end on all of the tests' screens. A session that was opened
  on an iPad in portrait is above its end after the turn to landscape either way (observed on 2027-01-01 in Chromium
  156).
- **Round corners of an element that scrolls can stay unpainted.** With its background and its corners on the element that
  scrolls, the page of a session had transparent corners in the pictures of the iPhone, which are white in dark mode too.
  They are painted with the background and the corners on an element around it that clips (observed on 2027-01-02 in
  Chromium 156, only while it emulates a phone).
- **CodeMirror shows a text before it has all of its colors.** It stops its first parse after 20 ms and colors the rest
  later. With Chromium's CPU slowed down 20 times, 1 of 17 colored parts was there for about a second. The screenshot
  test therefore waits for the last colored part. CodeMirror also keeps only the lines near the visible ones in the page
  (observed on 2027-01-01 with `@codemirror/view` 6.44.5 and `@codemirror/language` 6.13.1 in Chromium 156).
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
- **For a WebSocket, that argument also needs the origin with `ws://`**, after a comma. Without it, Chromium left
  the cookie out. It never sent a `Sec-Fetch-Site` with a WebSocket (observed on 2026-12-31 in the same way).

## Terminals

- **The fit addon counts padding on the element that xterm.js is opened in as room for text**, so the last row can be
  cut off. It takes that element's height and width, which include the padding with Tailwind's `box-sizing:
  border-box`. The padding around a terminal is therefore on one more element outside (read in `@xterm/addon-fit`
  0.11.0).
- **xterm.js can change its number of columns right after it has opened.** It rounds the width of a cell depending on
  the number of columns it had before, so a second `fit()` gave other columns than the first for 18 of 600 widths, and
  further ones changed nothing. A test that compares the sizes of two openings therefore fails now and then (observed
  on 2026-12-31 with `@xterm/xterm` 6.0.0 and `@xterm/addon-fit` 0.11.0).
- **A page can't tell why the server refused its WebSocket.** Chromium reports the close code 1006 for a 401 as for a
  lost connection, so the web UI asks `GET /api/me` whether the user is still signed in (observed on 2026-12-31).
- **An error in xterm.js freezes the page until a reload.** xterm.js throws it from a timer and draws nothing after it.
  `terminal.js` prevents the two known cases (observed on 2026-12-31 with `@xterm/xterm` 6.0.0, the causes read in its
  source):
  - The window gets smaller, `vim` starts, and the window gets larger again. `Buffer.resize` doesn't lower the maximum
    length of the buffer for full-screen programs while it is empty, so scrolling in it fails later (`start argument
    out of range`, in 10 of 10 tries). The page therefore resizes the terminal when such a program starts.
  - `ESC [1J` with the cursor in the last cell, while nothing has scrolled out of the window. `eraseInDisplay` changes
    the line after the cursor's, and there is none. The page skips this erase.
- **A huge count in an escape sequence blocks the tab for minutes**, such as `ESC [2147483647L`. xterm.js repeats `b`,
  `I`, `L`, `M`, `S`, `T` and `Z` as often as their count says. The page skips those with a count larger than the
  terminal. A long list of colors (OSC 4) does the same, because xterm.js needs quadratic time for it, so the page skips
  lists above 16 kB (observed on 2027-01-01 with `@xterm/xterm` 6.0.0).
- **Much output alone doesn't make the page fall behind in a test.** It draws plain text faster than a debug build of
  the server sends it: 4 MB in messages of 20 kB never left 1 MB waiting in 30 runs. One long message doesn't help,
  because the page is blocked until it is drawn. Messages that also erase the screen 1,000 times each worked in all of
  48 runs while the terminal filled the window (observed on 2026-12-31).
- **Erasing the screen doesn't make the page fall behind in a narrow terminal**, because it takes time in proportion to
  the terminal's size. In the right panel, a terminal has 22 columns in the browser's default window, and the test,
  running alone, passed in 0 of 4 runs. In a window of 1470 pixels, it passed in 10 of 10 (observed on 2027-01-02 in
  Chromium 156).

## Dioxus

- **`option_asset!` hides a missing file.** Without the stylesheet, the app built and had no styles. It still had
  none after `mise run css`, because Cargo didn't know to compile it again. `asset!` stops the build instead.
- **`dx` bundles each script in an asset folder again, by itself.** The output of esbuild's `--splitting` grew that way
  from 23 KB to 587 KB for the first file (compressed). `dx` bundles a single file with
  `AssetOptions::js().with_module(true)` again too. One without imports kept its size and its exports, in debug and
  release builds, and `await import(...)` could load it (tried on 2027-01-01 with Dioxus 0.7.10 in Chromium 156, for
  the editor of [0060](../adr/0060-read-files-in-the-right-panel.md)).
- **`dx build --example` compiles development dependencies for the browser**, so those that can't run there are limited
  to other targets in `crates/ui/Cargo.toml`.
- **`dx build` hides Tailwind's errors.** When its own Tailwind couldn't find daisyUI, it reported success and built an
  app without styles.
- **`dx` rewrites the stylesheet for older browsers when it builds the page**, with Lightning CSS. `light-dark()` became
  variables and a `prefers-color-scheme` rule. In Chrome 120, which doesn't know the function, a prompt then had the
  right background in light and in dark mode. With Tailwind's output, which still has the function, it had none. An
  asset with `with_minify(false)` or a browserslist file with only new browsers would end that (the rewriting observed
  with the Dioxus CLI 0.7.10, what ends it read in its `opt/css.rs` on 2027-01-02).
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
- **A route with `?:..panels` passes its whole query to one type, and has a `?` even if that type displays nothing.**
  The type implements `From<&str>` and `Display`. The router writes the URL from the route when the page loads, so `/`
  became `/?`. Links given as strings stay as they are (observed on 2026-12-30 with `dioxus-router` 0.7.10 in Chromium
  156).
- **That type gets the query already percent-decoded**, so it can't tell a `&` in a file's name from one that separates
  two parts. When the router writes a URL, it encodes spaces, `"`, `#`, `<`, `>` and everything outside ASCII, but not
  `%` (tried on 2027-01-01 with `dioxus-router` 0.7.10 in Chromium 156).
- **A link that ends in a bare `?` never counts as the page that is open.** Each click on it added a history entry, so
  the Back button seemed dead, and the link got no `aria-current`. `Link` and `WebHistory::push` compare it with the
  browser's URL, and the browser reports no query for a bare `?` (observed on 2026-12-30 with `dioxus-web` 0.7.10 in
  Chromium 156).
- **`onmounted` can run before the stylesheet has loaded.** `dioxus-web` 0.7.10 adds the stylesheet's link to the page
  only after the first render, and nothing waits for it to load (read in its `document.rs` and `mutations.rs`). A page
  that scrolled to its end in `onmounted` stopped 188 px above it, because it grew when the styles arrived (observed on
  2026-12-29 in Chromium 156). `Styles` therefore shows its children only once the stylesheet has loaded or failed to.
- **A route's component stays when only its parameters change, and `use_resource` keeps the old value until the new one
  arrives.** Going back from one session to another therefore showed the old transcript under the new URL. The
  resource's `state()` tells whether its value is current (observed on 2026-12-29 with Dioxus 0.7.10).
- **A `key` works only in a list.** On the only component that a component returns, it is ignored (read in
  `dioxus-core` 0.7.10's `diff/node.rs`). Going through the browser's history from one terminal straight to another
  kept the old one under the new URL, and it got what was typed (observed on 2026-12-31).
- **`dx serve` doesn't notice a change to a file in a folder that `asset!` includes**, such as `terminal.js`.
  `dx build` does (observed on 2026-12-31 with the Dioxus CLI 0.7.10).
- **A layout component stays mounted when the route inside it changes.** Its requests aren't repeated, its scroll
  positions stay, and CSS transitions run from one route to the next (observed on 2026-12-30 with `dioxus-router` 0.7.10
  in Chromium 156).
- **A drag handle gets every move of the mouse while a pseudo-element on it covers the page**, such as one with
  `after:fixed after:inset-0` that is there only during the drag (observed on 2026-12-30 with `dioxus-html` 0.7.10 in
  Chromium 156, for the panels of [0055](../adr/0055-split-the-web-ui-into-three-panels.md)):
  - Touches need no such help. They always go to the element they started on. But a second finger that touches the page
    during a drag starts on the handle too, because the pseudo-element is there. `is_primary()` is false for it.
  - The handle doesn't notice a mouse button that is released outside the window, but the next move reports no held
    button.
  - The browser's own pointer capture is available through `dioxus::web::WebEventExt`. With it, a fast drag started to
    drag a link in the list, unless `mousedown` was cancelled.
- **`onresize` also runs for an element that isn't displayed**, with the size 0 (observed on 2026-12-30 with
  `dioxus-html` 0.7.10 in Chromium 156, and there with a plain `ResizeObserver` too).
- **[`dioxus-test`](https://github.com/DioxusLabs/dioxus-test), by the Dioxus team, tests components without a
  browser**, but needs Dioxus 0.8, isn't on crates.io yet, and takes no screenshots.
