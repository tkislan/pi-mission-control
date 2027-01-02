# 0061: Connect terminals in Rust, and leave only xterm.js to JavaScript

- Status: Accepted
- Date: 2027-01-02

## Context

The web UI is in Rust ([0013](0013-build-the-web-ui-with-dioxus.md)), but xterm.js, which draws its terminals
([0058](0058-open-terminals-from-the-web-ui.md)), is a JavaScript library. Some JavaScript of our own has to handle it.
Nothing checks that code before the browser tests do.

## Decision

`terminal_connection.rs` has the connection: what it sends and when, connecting again, skipping output when the screen
falls behind, and the end of the sign-in. Its messages are `protocol`'s own types. `terminal.js` only handles xterm.js:
its size, its input, and the workarounds for its errors. The two talk over the channel of Dioxus's `document::eval`.

The WebSocket is the one in `gloo-net`, which already makes the web UI's requests. It needs `futures-util`, and the wait
before the next try needs `gloo-timers`. Dioxus brings both into the build anyway.

## Alternatives

- **The connection in JavaScript too.** About half the code, because nothing has to cross between two languages. But its
  messages would be written by hand, without `protocol`'s types.
- **Everything in Rust but xterm.js itself, with `wasm-bindgen`.** One language for our own code. But each part of
  xterm.js that we use would need a declaration by hand, which the compiler can't compare with xterm.js. Not tried.

## Consequences

All output crosses from Rust to JavaScript. In Chromium, with debug builds, 3.4 MB of lines took about 1.05 seconds
either way. A typed key appeared after about 15 ms, and after 12 with the connection in JavaScript.
