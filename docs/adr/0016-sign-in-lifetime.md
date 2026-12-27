# 0016: End a sign-in after 7 idle days, or 30 days at most

- Status: Accepted, the 30 days and the setting for the 7 superseded by [0048](0048-sign-in-with-a-jwt.md)
- Date: 2026-12-13

## Context

[0005](0005-web-ui-with-password-sign-in.md) keeps the sign-in in a JWT cookie but doesn't say
how long it lasts. People should stay signed in while they use the app, and not forever.

## Decision

The JWT is valid for 7 days. When a request arrives with one that is more than a day old, the
response replaces it with a new one for another 7 days. Both limits hold:

- 7 days without a request ends the sign-in. This is the default and can be configured.
- 30 days after the password was entered, the sign-in ends, however active the user is. No
  renewal runs past that point.

There is no separate refresh token. Every token carries the time of the sign-in and an ID for
it, and renewal copies both. This changes 0005: the ID names the sign-in, not one token, so
rejecting it also rejects every token renewed from it.

## Alternatives

- **A short-lived token with a long-lived refresh token.** Common when an API can't look anything up
  on each request. Here the refresh token would have to expire after 7 idle days as well, or
  the idle limit would mean nothing, and several requests renewing at once need special care.

## Consequences

30 days is the most that [NIST](https://pages.nist.gov/800-63-4/sp800-63b.html) recommends, and
only at its lowest assurance level.

A stolen token can be renewed like any other, so until the rejection table exists a thief keeps
access until the 30 days are over, even after the owner signs out or changes their password. The
first version goes without the table. It has to exist before the first production deployment.

An event stream is closed when the token it was opened with expires, and the client reconnects with
the renewed one. Once sign-ins can be rejected, rejecting one closes its streams too.
