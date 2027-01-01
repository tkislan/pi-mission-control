# 0057: Read a branch's pull request when a client asks

- Status: Accepted
- Date: 2026-12-31

## Context

The app knows the branch of the checkout that a host works in
([0044](0044-confirm-registration-and-keep-git-status-in-memory.md)), and can commit, push and switch branches there
([0052](0052-change-a-hosts-checkout.md)). It can't tell whether the branch has a pull request on GitHub, or whether it
is reviewed or merged.

The host can read that with GitHub's command line tool `gh`
([dev-host's 0019](https://github.com/tkislan/dev-host/blob/main/docs/adr/0019-read-github-through-gh.md)), but there is
no call for it.

## Decision

`GET /api/hosts/{name}/github/pull-request` makes the call `readPullRequest`. It answers 200 with the pull request of
the checkout's current branch: its number, URL, state, size and review decision. It is found by the branch's name, so it
can be from an earlier branch with that name. The `directory` in the query can name any checkout that the host's user
can reach, as with git actions (0052).

The host looks up a pull request only when a client asks. Neither the app nor the host stores the answer, or repeats the
lookup by itself.

The answer is `null` when the branch has no pull request, and also when the host couldn't read one, for example because
`gh` is missing or there is no network. A client must not present `null` as "no pull request".

## Alternatives

- **Letting the host report the pull request by itself,** as it does the git status (0044). A client would see a review
  or a merge without asking. But nothing in the checkout changes when a pull request is reviewed or merged, so the host
  would have to poll GitHub. `gh event listen` could replace the polling only in part: it is a preview that GitHub
  refuses to accounts that aren't enabled for it, and it doesn't report a new pull request.

## Consequences

A client sees a review or a merge only when it asks again. Each time, the host starts a `gh` process, which asks GitHub.

The app can't tell why it got `null`. The host logs the reason, at the level `debug`.
