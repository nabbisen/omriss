# Handoff: RFC-091 — A Release With No Hand Steps

Related RFC: `../../proposed/091-a-release-with-no-hand-steps.md`

Lifecycle status: inherited from RFC-091.

0.19.0 items 1a and 1b (owner approval, 2026-12-07). A release asks one thing
of the owner: the authorization, in words, to the architect (RFC-091 §8; the
approval click was withdrawn on 2026-12-24). Nothing is ever handed to the
owner to run.

Reports: PR 1 `.git-exclude/review-request/091-windows-checks/README.md` (accepted); PR 2 `.git-exclude/review-request/091-publishing/README.md` (accepted); PR 3 `.git-exclude/review-request/091-dry-run-tag/README.md` (accepted; RFC-089 §9.8)

Files:

- `task-breakdown-pr-plan.md` — the PRs, constraints, gates and proofs

## PR 4 — the click withdrawn (RFC-091 §8, 2026-12-24)

The order is RFC-091 §8.6, and item 5, §8.7 (the read-only `store-check` before `release`): remove `approve` and the `dry_run` input; publish
only on a tag push; the wiring checked with mutations; `RELEASE_CHECKLIST.md`
without the click. The environments' tag rule is set by the architect, not
in this PR. It blocks the 0.19.0 tag.

Report to: `.git-exclude/review-request/091-no-click/README.md`

## PR 4b — the Store CLI pinned and checked (RFC-091 §8.9 d)

PR 4 accepted. The order is RFC-091 §8.9, item d. It holds the 0.19.0 tag.

Report to: `.git-exclude/review-request/091-store-cli-pin/README.md`

## PR 4c — the dry run rehearses the CLI's install (RFC-091 §8.10 a)

PR 4b accepted. One step in `package`: `install-msstore.sh`, no secret,
with a wiring check and its mutation. It holds the 0.19.0 tag.

Report to: `.git-exclude/review-request/091-dry-run-install/README.md`

## PR 5 — the Store's "What's new in this version" (RFC-091 §8.12)

0.19.0 was released through the pipeline with no hand step. `publish` leaves
the listing's release notes as the previous submission had them. The order
is §8.12 a–d:
- `--noCommit`, then the notes set in every language, read back, then the
  commit;
- a script tested against a fake `msstore`, with mutations.

First investigate the four points in §8.12, from the CLI's source at
`v0.4.5`. Stop and report if any differs. It holds the next release's tag.

Report to: `.git-exclude/review-request/091-store-release-notes/README.md`

Investigated (review 139). Build it in the order of RFC-091 §8.13 (D): the
CLI's own `Upload.zip` uploaded again after the notes' `PUT`, with the
guards §8.13 lists. Report to the same path.

## PR 5b — the temp root set, the Windows paths rehearsed (RFC-091 §8.14)

PR 5 accepted (review 140). §8.14 a: one temp root under `runner.temp`, given
to both Store steps as `TMP`/`TEMP` and to the script explicitly. §8.14 b:
`package` runs the script's cases and one real `curl` call on `windows-latest`.
It holds the next release's tag.

Report to: `.git-exclude/review-request/091-store-notes-windows/README.md`

## PR 5c — the release mutations in their own CI job (RFC-091 §8.15 b)

PR 5b accepted (review 141). `test-release-facts.sh --mutations` moves out of `lint`
into a parallel job of its own; nothing dropped or sampled. It does not hold a tag.

Report to: `.git-exclude/review-request/091-mutations-job/README.md`

