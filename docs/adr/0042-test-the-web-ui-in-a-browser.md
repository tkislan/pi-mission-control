# 0042: Test the web UI from Rust, in a browser from a container

- Status: Accepted, the table of screens superseded by [0055](0055-split-the-web-ui-into-three-panels.md)
- Date: 2026-12-23

## Context

The web UI needs three kinds of tests: whole screens in the running app, single components, and how both look. The user
doesn't want tests in TypeScript, or the npm packages that come with them.

## Decision

Tests are written in Rust with [`thirtyfour`](https://github.com/stevepryde/thirtyfour), a client for the protocol that
Selenium uses. They control the Chromium in Selenium's own container image. Docker Compose provides it next to Postgres,
and a service container does in CI. The image's version is pinned, so everyone gets the same browser and fonts.

`crates/ui/examples/gallery.rs` is a small app of our own, in place of a tool like Storybook. It shows one screen or
component at a time with fixed data, called a story, for people to look at and for tests to open. Being an example, it
is never part of the app.

A screenshot test compares the visible part of a page with pictures in `crates/ui/tests/screenshots`, and fails if a
single byte differs. It always does so at three sizes, so that no screen is designed for only one of them:

| Screen | Size in CSS pixels |
|---|---|
| iPhone 16 | 393 × 852 |
| iPad 11" of 2025, upright | 820 × 1180 |
| MacBook Air 13", at its default scaling | 1470 × 956 |

These are whole screens. A browser's own bars leave a page less height.

Tests find elements by their `data-testid`, so that a change to a page's structure or looks doesn't break them.

The tests serve the built pages with `axum` and `tower-http`, which the server's decisions chose already
([0014](0014-serve-http-with-axum.md), [0023](0023-server-libraries.md)).

## Alternatives

All but `fantoccini` and `chromiumoxide` were tried on 2026-12-23 ([details](../kb/ui-testing.md)).

- **[Playwright](https://playwright.dev).** Its screenshots needed no help from us, and it can test Safari's engine, but
  its tests are written in TypeScript.
- **[`playwright-rs`](https://github.com/padamson/playwright-rust).** Tests in Rust, but it runs Playwright's Node
  program underneath. It is pre-1.0 and almost all by one person, and saved unfinished transitions as the expected
  picture.
- **[`fantoccini`](https://github.com/jonhoo/fantoccini).** The same protocol with fewer helpers.
- **[`chromiumoxide`](https://github.com/mattsse/chromiumoxide).** Controls Chrome without Selenium, but leaves waiting
  for the page to us.
- **[Blitz](https://github.com/DioxusLabs/blitz), Dioxus's own renderer.** Needs no browser, but can't draw daisyUI.
- **[`dx-story`](https://github.com/matheusb432/dx-story) for the gallery.** Two crates with one release, and its own
  colors reached our components.

## Consequences

The tests open what `dx build` made last, so they miss a change to the UI until it is built again.

Safari isn't tested, although many phones use its engine. The sizes are set in a way only Chromium supports, so the
tests can't move to Firefox.

A new version of the image can change every screenshot. They were made on x86-64, and the image for ARM wasn't tried.
