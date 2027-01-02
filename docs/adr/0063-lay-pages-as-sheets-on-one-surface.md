# 0063: Lay pages as sheets on one surface

- Status: Accepted
- Date: 2027-01-02

## Context

The web UI had the look of daisyUI's built-in themes ([0024](0024-web-ui-libraries.md)). Lines separated the three
panels of [0055](0055-split-the-web-ui-into-three-panels.md), the headers were grey bars, and lists were in boxes. The
open page looked like the panels around it.

## Decision

One surface holds the headers and both side panels, with no line between them. What someone opens lies on it as a sheet
with round corners: the page in the middle, an open file, and a terminal. The login form is a sheet too.

From 768 pixels, a gap of 8 pixels separates a sheet from the next one and from the window's edges. The handles that
resize the side panels lie in the gaps beside the page. Below 768 pixels, a sheet fills the width, and only its upper
corners are round.

A sheet never scrolls itself, only an element inside it does, and the gap around the page is padding on the element
around it. Round corners on an element that scrolls stayed unpainted on a phone, and a margin on it made a session lose
its place ([what was observed](../kb/ui-testing.md#screenshots)).

The theme is plain CSS variables in `crates/ui/styles.css`, under the names that daisyUI's components read. daisyUI is
loaded with `themes: false`, so it brings no colors of its own. Three variables make up the layout:

| Variable | Used for |
|---|---|
| `--color-base-100` | A sheet |
| `--color-base-200` | The surface around the sheets |
| `--color-base-300` | Every line |

`light-dark()` gives each color its light and its dark value in one place. Which one applies still follows the system.

A terminal stays black in light mode too. The host tells programs that ask for the background color that it is black,
and they pick readable colors for that.

## Alternatives

- **daisyUI's built-in themes.** No colors to maintain here. But the user wanted other colors than theirs.
- **daisyUI's plugin for custom themes.** It is a second file, which mise would have to download next to `daisyui.mjs`
  ([0043](0043-update-dependencies-with-renovate.md)). One CSS rule does the same.

## Consequences

A daisyUI component that needs a variable the theme lacks, such as `--color-warning`, has no color, and nothing reports
it. Without `--color-neutral`, code blocks had no background.

`light-dark()` needs Chrome 123, Firefox 120, or Safari 17.5
([MDN](https://developer.mozilla.org/en-US/docs/Web/CSS/color_value/light-dark#browser_compatibility), looked up on
2027-01-02). Older browsers show the colors too, but only because the Dioxus CLI rewrites the function when it builds
the page ([what it depends on](../kb/ui-testing.md#dioxus)).

No screenshot covers a dark system or a terminal, which the gallery can't show without a server. A change to either has
to be looked at by hand.

None of this was tried in Safari, which iPhones and iPads use.
