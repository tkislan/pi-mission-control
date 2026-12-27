# 0011: Share client logic in a Rust core built with Crux, under native apps

- Status: Accepted, postponed by [0050](0050-keep-ui-state-in-dioxus-for-now.md)
- Date: 2026-12-13

## Context

The web UI comes first. Mobile and desktop apps may follow, and they should use the platform's
own widgets, not a webview. No Rust framework does that well on every platform today, so each
app's UI will be written separately. What can be shared is everything under it: models, state,
and controllers.

## Decision

That part is a `client` crate built with [Crux](https://github.com/redbadger/crux). The core
turns events into a new state and a list of effects. It decides what to request, parses what
comes back, and owns the rules for retrying and catching up. It does no I/O and knows no UI;
each client carries out the effects and shows the result.

Crux was chosen because the core needs this structure with or without a framework. Crux brings
it ready-made, along with test helpers and generated Swift and Kotlin bindings, and Photoroom
[runs it in production](https://www.photoroom.com/inside-photoroom/building-live-collaboration-in-rust-for-millions-of-users-part-4)
for all its users.

The web UI uses the core directly, as a Rust crate. A native app links it as a library, calls
it through bindings Crux generates, and is written in the platform's own toolkit, such as
SwiftUI on Apple devices. The bindings are set up when the first native app is started and not
before.

Native apps make requests with the platform's networking, such as `URLSession`. It brings proxy
settings, managed certificates, and background transfers, and the code it takes is small
because the core has already decided everything. The browser needs the same split, since Rust
can't open sockets there.

What the core hands to the UI covers only the part of a session being shown, never the whole
transcript.

The Crux version is pinned and upgraded on purpose.

## Alternatives

- **A plain crate with [UniFFI](https://github.com/mozilla/uniffi-rs).** No framework to follow,
  but effects, test helpers, and the mobile side of the bindings would be ours to design.
- **[WaterUI](https://github.com/water-rs/waterui).** The closest to React Native in Rust, but it
  uses native widgets only on iOS and draws its own on Android. Young, and written almost
  entirely by one person.
- **Dioxus on mobile and desktop.** Runs in a webview.
- **Networking in the core.** One implementation instead of one per platform, but it gives up
  the above and needs its own HTTP stack shipped and updated. Crux can handle an effect in
  Rust, so this can change later without touching the core's logic.

## Consequences

Tried on 2026-12-13 with Crux 0.20: a core that connects, sends prompts, and applies streamed
text took about 96 lines and compiled for the web.

Crux rebuilds everything the UI shows after each update. With a 3 MB transcript that took about
1 ms per piece of streamed text, and about as long again to encode it for a mobile app, before
decoding. This is why the core exposes only the visible part.

Crux is pre-1.0, and each of its four releases in 2026 broke something. Red Badger, a
consultancy, maintains it, and two of its people wrote 86% of the past year's commits. If it
were abandoned, the models and update logic would carry over to a plain crate.

Open bugs touch long-lived streams, which our connection is: a
[leak](https://github.com/redbadger/crux/issues/484), a
[dropped task](https://github.com/redbadger/crux/issues/577), and
[reordering in generated Swift](https://github.com/redbadger/crux/issues/621). The last affects
only an iOS app.

Screens are written again for each platform.
