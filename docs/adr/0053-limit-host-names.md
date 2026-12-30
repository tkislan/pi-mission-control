# 0053: Allow only lowercase letters, digits, `-`, and `_` in a host's name

- Status: Accepted
- Date: 2026-12-29

## Context

A host is identified by its name ([0039](0039-identify-hosts-by-name.md)). The name is in the paths of the server's API
([0048](0048-start-and-read-sessions.md)), and now also in the URL of a session's page
([0054](0054-fold-the-agents-steps.md)). The server refused only a blank name, so a name could contain characters that
mean something else in a URL, such as `/`, `%`, or `#`.

## Decision

A host's name has at least one character, and only `a`-`z`, `0`-`9`, `-`, and `_`. The server refuses a host with any
other name. It closes the connection with a reason that names these characters.

Pi's session IDs have only letters, digits, `-`, `_`, and `.` (checked in Pi 1.12.0). So nothing in the URLs of hosts
and sessions needs encoding, and the code that builds them doesn't encode anything.

dev-host checks the same rule when it starts. A wrong name ends it at once, with an error that names the variable to
set. Otherwise it would try again every 5 seconds, and be refused each time.

## Alternatives

- **Any name, encoded by the web UI.** Every machine could keep its hostname as its name. But encoding the links isn't
  enough. When a page loads, the Dioxus router ([0051](0051-give-each-page-a-url.md)) decodes the URL and writes it
  again, and leaves a `/` or `%` in a name as it is. For a host called `team/box`, a reload turns `team%2Fbox` into
  `team/box`, which is another path. Preventing that needs a type of its own for the name in the route.

## Consequences

dev-host uses the machine's hostname when `DEV_HOST_NAME` isn't set. It doesn't start on a machine whose hostname has
other characters, such as `Someones-MacBook.local`, until `DEV_HOST_NAME` is set there.

A host that was stored under another name stays in the list as offline, and is listed as a new host once it has a valid
name.
