# 0013: Build the web UI with Dioxus

- Status: Accepted
- Date: 2026-12-13

## Context

The web UI should be written in Rust and sits on the shared core
([0011](0011-share-client-logic-in-a-rust-core.md)). Native apps take a while to build, and a
rough desktop or mobile app is useful before they exist.

## Decision

[Dioxus](https://dioxuslabs.com) 0.7, web first. The same code can then ship as desktop and
mobile apps in the system's webview. Those are a stopgap: the native apps in 0011 replace them.

The UI is a static app served by the server. Dioxus's own server functions aren't used. It
uses the message types directly, so [0006](0006-protocol-types-from-json-schema.md) applies only
to the Pi extension.

## Alternatives

Dioxus, Leptos, and Yew each ran the same 200-message transcript with streamed text in Chromium
on 2026-12-13. All updated in half a millisecond or less.

- **[Leptos](https://leptos.dev).** Smaller download (130 KB against 176 KB compressed), more
  active, and used most in Crux's own examples. It is for the web only.
- **[Yew](https://yew.rs).** Also smaller, but slower development and web only.
- **TypeScript.** The largest choice of ready-made parts for Markdown, code, and long lists, but
  a second language in this repository and generated types.

## Consequences

Anything that belongs to one platform, such as storing the sign-in or opening the event stream,
stays in one small module. Outside the browser the code runs natively, so browser APIs aren't
available to it, and there is no sign-in cookie: those apps send the JWT in a header.

Android is the weak spot. Open reports include
[buttons that don't respond](https://github.com/DioxusLabs/dioxus/issues/5786) and
[a white screen at launch](https://github.com/DioxusLabs/dioxus/issues/5878).

Text from a session is untrusted, and a script running in this page could send prompts, which
amounts to a shell on every paired machine. Raw HTML in Markdown must never reach the page.
