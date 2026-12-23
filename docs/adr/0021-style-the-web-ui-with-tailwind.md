# 0021: Style the web UI with Tailwind, for phones first

- Status: Accepted, the Dioxus CLI running Tailwind superseded by [0043](0043-update-dependencies-with-renovate.md)
- Date: 2026-12-13

## Context

The app exists for people who are away from the machine running Pi, and they mostly have a phone with
them.

## Decision

Screens are designed for a phone first and then use the extra room on larger ones.

Styles are written with [Tailwind CSS](https://tailwindcss.com). The Dioxus CLI downloads and runs it
by itself, so it needs no Node.

## Alternatives

- **Plain CSS.** No tool at all, but names and a structure for the styles would be ours to keep in
  order.

## Consequences

The Dioxus CLI decides which Tailwind version is used, so upgrading it can change styles.
