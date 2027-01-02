# 0049: Sign in with a JWT, and let API keys only connect hosts

- Status: Accepted, letting every `GET` from other sites through superseded by [0058](0058-open-terminals-from-the-web-ui.md)
- Date: 2026-12-27

## Context

[0005](0005-web-ui-with-password-sign-in.md) and [0016](0016-sign-in-lifetime.md) decided that users sign in with a
password and stay signed in through a JWT in a cookie. Until that existed, an API key gave access to its user's host
list ([0038](0038-api-keys-for-the-first-version.md)), files
([0046](0046-reach-every-file-of-the-hosts-user.md)), and sessions ([0048](0048-start-and-read-sessions.md)), and every
host stores such a key.

## Decision

A user signs in with a username and a password and gets a token, which every route for users needs. API keys only
connect hosts, through `GET /api/hosts/connect`.

| Request | Success | Failure |
|---|---|---|
| `POST /api/sign-in` with the JSON `{"username", "password"}` | 200, `{"username"}`, and the cookie | 401 for a wrong username or password, 422 for a body that isn't an object with a valid username and password as below, 413 above 16 KiB, 503 when no password check is free within a second |
| `GET /api/me` | 200, `{"username"}` | 401 when not signed in |
| Every other route for users | The route's own answer | 401 when not signed in |

- **Token.** A JWT signed with HS256. It holds the user's ID (`sub`), the username (`username`), a random ID of the
  sign-in (`sid`), when the password was entered (`auth_time`), when the token was signed (`iat`), and when it expires
  (`exp`). The server stores nothing about it.
- **Cookie.** It is named `sign_in` and has `HttpOnly`, `Secure`, `SameSite=Strict`, `Path=/`, and a `Max-Age` that ends
  with the token.
- **Header.** The same token works as `Authorization: Bearer`, for clients that aren't browsers. They take it from
  `Set-Cookie`, because the body doesn't contain it. A request with both a cookie and a header needs both to be valid
  and to belong to the same user, or it gets 401.
- **Lifetime.** A token is valid for 7 days, and the response to a request with one that is more than a day old carries
  a new one. A sign-in ends 30 days after the password was entered. This is as in 0016, except that neither limit is a
  setting.
- **Signing key.** `MISSION_CONTROL_SIGNING_KEY` is required and at least 32 bytes long
  ([0019](0019-ship-one-container.md)). `jsonwebtoken` signs with a small HS256 implementation of ours, made from `hmac`
  and `sha2`.
- **Other sites.** A request other than `GET`, `HEAD`, or `OPTIONS` gets 403, unless its `Sec-Fetch-Site` is
  `same-origin` or `none`, or it has neither `Sec-Fetch-Site` nor `Origin`.
- **Caching.** Every response of the API has `Cache-Control: no-store`.
- **Usernames.** They have 1 to 25 characters, only lowercase letters from a to z and digits. The database refuses to
  store any other.
- **Passwords.** They have 15 to 30 characters, only printable ASCII: letters, digits, punctuation, and the space. The
  server refuses to create a first account with any other password or username. A sign-in with a password that is only
  too short gets 401, like any wrong one.
- **Hashes.** New ones use Argon2id with 7 MiB, 5 passes, and 1 lane (`m=7168,t=5,p=1`). Stored ones keep working,
  because each names its own settings. For an unknown username the server hashes the password anyway, so that the time
  doesn't show which usernames exist.
- **Many sign-ins at once.** At most 4 passwords are checked at once. A sign-in that waits longer than a second for its
  turn is refused, so that waiting ones don't pile up. A request to sign in has at most 16 KiB.

## Alternatives

- **A table of sign-ins in the database.** Signing out and rejecting a stolen token would work from the start, but need
  one lookup per request. The token alone needs none. The user turned the table down.
- **180 days until the password is needed again.** Someone who uses the app every day would enter it twice a year
  instead of every month, but a stolen token would work six times as long.
- **`jsonwebtoken`'s own `rust_crypto` feature.** No signing code of ours, but it adds 30 packages to `Cargo.lock`
  instead of 3. It includes RSA and elliptic curves, which HS256 doesn't use.
- **`tower-http`'s check of other sites**, which [0023](0023-server-libraries.md) chose. It came with version 0.7.0, and
  this repository uses 0.6.11. Without a `Sec-Fetch-Site` it compares `Origin` with `Host`, so it relies on the proxy to
  pass `Host` on.
- **Argon2's default settings**, which 0023 chose: 19 MiB and 2 passes.
  [OWASP](https://cheatsheetseries.owasp.org/cheatsheets/Password_Storage_Cheat_Sheet.html) lists both settings and
  rates them as equally strong. Four checks at once would take 76 MiB instead of 28.
- **Longer passwords, and Unicode in passwords and usernames.**
  [NIST](https://pages.nist.gov/800-63-4/sp800-63b.html) recommends allowing passwords of at least 64 characters, and
  Unicode in them. But a browser's `maxlength` counts some characters, such as emoji, differently than the server and
  the database, and two devices can send the same letter as different bytes. The user chose the simple rule. It refuses
  long passphrases, and a password manager set to more than 30 characters has to be set lower.

## Consequences

This ends the access that 0038, 0046, and 0048 gave API keys. It also replaces:

- the list of what a token holds (0005),
- what the first account's username and password may contain ([0035](0035-first-account-rights-and-password.md)), except
  the minimum of 15 characters,
- the setting for the 7 days (0016),
- the check of `Origin` alone ([0012](0012-rest-and-sse-for-ui-clients.md)) and its comparison with `Host` (0019),
- Argon2's default settings, and `tower-http` for refusing other sites (0023),
- the sign-ins that Postgres was to keep ([0033](0033-route-sessions-to-the-host.md)).

A stolen token can be renewed until 30 days after the password was entered. Only a new signing key cuts it off, and
that signs everyone out. Rejecting single sign-ins has to exist before the first production deployment.

A proxy that asks for a password of its own and passes the `Authorization` header on locks browsers out, because the
header isn't a valid token. Traefik's `basicAuth` [does
that](https://doc.traefik.io/traefik/middlewares/http/basicauth/) unless `removeHeader` is set.

A browser can sign in only over HTTPS or at `http://localhost`. At another `http://` address, Chromium dropped the
cookie and sent no `Sec-Fetch-Site` ([details](../kb/ui-testing.md)).
