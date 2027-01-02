# 0058: Open terminals from the web UI

- Status: Accepted, the pages of terminals superseded by [0062](0062-show-terminals-in-the-right-panel.md)
- Date: 2026-12-31

## Context

Someone away from a host needs a shell there, to look around, run a command, or use a program such as `vi`. The web UI
can't open one. A prompt already gives the app a shell on the host
([0046](0046-reach-every-file-of-the-hosts-user.md)), so a terminal gives nobody new rights.

Terminals were planned for after the first version. The user decided to build them now.

## Decision

The host runs the shells and keeps a copy of each terminal's screen
([what was tried](https://github.com/tkislan/dev-host/blob/main/docs/kb/terminals.md)). A terminal goes on while nobody
looks at it. It ends when its shell exits or the host stops.

**Between server and host**, messages use the WebSocket that the host already keeps open. None of them needs an answer,
so all are JSON-RPC notifications ([0007](0007-json-rpc-over-the-websocket.md)):

| From | Message | Meaning |
|---|---|---|
| Server | `openTerminal` `{id, columns, rows}` | Open a terminal if none has this ID, then attach to it |
| Server | `attachTerminal` `{id, columns, rows}` | Send the current screen, then new output, or `terminalEnded` if it has ended |
| Server | `resizeTerminal` `{id, columns, rows}` | Change the size |
| Server | `writeTerminal` `{id, data}` | Type this into the terminal |
| Host | `terminals` `{ids}` | The open terminals: after each change, and after each `registered` when there are any |
| Host | `terminalOutput` `{id, data}` | What the terminal shows next |
| Host | `terminalEnded` `{id}` | The shell has ended, and all its output has been sent |

The server keeps each host's list in memory, and empties it when the host disconnects.

**Between browser and server**, each open terminal page has a WebSocket of its own, at
`GET /api/hosts/{name}/terminals/{id}`. The browser sends `{"open": {columns, rows}}`, the same with `attach` or
`resize`, or `{"write": "…"}`. It gets the terminal's output as plain text. Close code 1000 means that the terminal has
ended. After any other end, the browser connects again. It can't see why a connection was refused, so it first asks
`GET /api/me`, and a 401 leads to the login page.

- **Pages.** `/hosts/:host/terminals/new` picks a random ID and leads to `/hosts/:host/terminals/:id`. That page fills
  the window with the terminal, without the panels of [0055](0055-split-the-web-ui-into-three-panels.md). Going back
  opens the panels anew: their list has the new terminal, and their widths are reset.
- **xterm.js** (`@xterm/xterm` with `@xterm/addon-fit`) draws it. Like Tailwind
  ([0043](0043-update-dependencies-with-renovate.md)), both are pinned in `mise.toml`, and mise downloads them.
- **Opening and attaching.** The browser sends `open` until it has had output, and `attach` on every connection after
  that. A reconnect therefore never replaces a shell that the page has shown. After a restart of the host, a new shell
  would look like the old one, and the next command would run in the wrong place.
- **Size.** All browsers that show a terminal share one size, the last one sent. A browser sends its size again when
  the terminal gets the focus and with each key, so it is right in the window that is in use.
- **Questions from programs.** A program can ask its terminal for the cursor's position or the background color. Only
  the host answers. If browsers did too, each would send an answer, and a late one would end up on the prompt as typed
  text.
- **A browser that falls behind.** The server keeps the last 256 messages about a host's terminals. A browser that is
  further behind is disconnected the next time it takes in output. It connects again and gets the current screen, not
  the output that it missed.
- **Other sites.** A WebSocket starts with a `GET`, which [0049](0049-sign-in-with-a-jwt.md) lets through. A request
  with an `Upgrade` header is now checked too, and gets 403 unless its `Sec-Fetch-Site` is `same-origin` or `none`.
  Chromium doesn't send that header with a WebSocket. Without it, the host and port in `Origin` have to be those in
  `Host`. A request with neither `Sec-Fetch-Site` nor `Origin` passes, because every browser sends an `Origin` with a
  WebSocket.
- **Sign-in.** The connection needs a sign-in, as every route for users does. It ends when the token that it was opened
  with expires.

## Alternatives

- **A second WebSocket from the host, or binary frames, for the output.** A second connection would keep output and
  other messages from waiting for each other. But it needs its own sign-in, reconnect, and link to the first one.
  Binary frames only save the JSON around the output, and add a second kind of message.
- **Output with positions that browsers confirm.** A browser could go on exactly where it stopped, and the host could
  wait for a slow one. But every side would have to keep state for each browser. The current screen is enough to go on.
- **tmux on each host.** Terminals would survive a restart of the host. But every machine would need tmux, and its keys
  and settings would come between the user and the shell.

## Consequences

This replaces the rule that every `GET` passes the check for other sites (0049), and that the web UI uses only REST and
server-sent events ([0012](0012-rest-and-sse-for-ui-clients.md)). Both still hold for everything that isn't a WebSocket.

The reverse proxy has to pass on the original `Host` header again, as [0019](0019-ship-one-container.md) says. If it
doesn't, Chromium can't open a terminal.

Comparing `Origin` with `Host` doesn't tell `http` from `https`. In Chromium, a page at `http://` on the app's own
address passes the check, but gets 401 because Chromium doesn't send the sign-in cookie with it. Firefox and WebKit do
send the cookie, and also `Sec-Fetch-Site: cross-site`, which gets 403 (observed on 2026-12-31 in Chromium 161,
Firefox 162, and WebKit 27.2).

Reloading the page of a terminal that has ended opens a new shell with the same ID.

A host sends a terminal's output even while nobody looks at it. A command that prints without a pause slows down
everything else on that connection. While `yes` ran, the list of sessions took 1.4 seconds at 10 Mbit/s, instead of 3 ms
(measured with a prototype on 2026-12-31).
