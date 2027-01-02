# 0062: Show terminals in the right panel

- Status: Accepted
- Date: 2027-01-02

## Context

A terminal opened on a page of its own that filled the window ([0058](0058-open-terminals-from-the-web-ui.md)). Nobody
could read a session and use a terminal next to it. The right panel of
[0055](0055-split-the-web-ui-into-three-panels.md) already shows a file beside the session
([0060](0060-read-files-in-the-right-panel.md)).

## Decision

Terminals are tabs of the right panel, after **Details** and **Files**. A terminal belongs to a host and not to a
session, so every session of a host shows the same ones. Each tab is named after its terminal's ID.

The button "+" after the tabs picks a random ID and opens a new terminal with it. Its tab is there at once, before the
host has reported the terminal. For an offline host, the button is missing.

`right=terminal/<id>` in the query of the URL says which terminal is open. The ID is encoded like the path of an open
file (0060). A reload and the Back button therefore lead to the terminal. Hiding the panel removes it from the URL,
which closes its connection, and its shell goes on.

Another session of the same host keeps the terminal open. A session of another host shows its details instead.

The web UI reads the hosts again each time the open terminal changes, also when someone leaves one. The tabs then have
the terminals that were opened since, and lack those that ended. If that fails, the hosts that were read before stay.

When a terminal opens in a panel narrower than 640 pixels, the panel grows to that width, as it does for a file. If a
file or another terminal was already open, the panel keeps its width, because someone may have dragged it narrower.
Below 768 pixels, the terminal covers the window.

The list of sessions shows no terminals any more. `/hosts/<host>/terminals/new` and `/hosts/<host>/terminals/<id>` are
no pages any more and lead to `/`. The WebSocket of a terminal keeps its path in the API.

## Alternatives

- **The page that fills the window, as in 0058.** A terminal has the most room there. But the session is out of sight,
  and going back opens the panels anew.
- **Terminals for each session.** The tabs would only have what belongs to the open session. But a terminal would run
  on unseen after its session is gone.

## Consequences

This supersedes:

- in 0058, what it says under "Pages"
- in 0060, that the right panel has two tabs, and the values of `right`
- in 0055, that the hosts are read only once. 0058 had changed that for the way back from a terminal, which no longer
  exists.

Reading the hosts again doesn't read their sessions again, so a new session still appears only after a reload.

A host without sessions offers no terminal, because the tabs need an open session.

On an iPad in portrait, a terminal has about 26 columns until someone hides the list of sessions. In landscape, it has
more than 60 next to the list and the session.

The tabs don't update by themselves. One that was opened in another browser is missing until the hosts are read again.
So is a new one, if someone leaves it before its host has reported it.

As in 0058, opening a terminal that has ended starts a new shell with the same ID. A reload does that, and so do the
Back button, a link, and a tab from before the terminal ended.

An ID with a `&` doesn't survive the URL, for the reason that 0060 gives. "+" makes IDs only from digits and lowercase
letters.
