# RFC-091 — Task Breakdown and PR Plan

Two PRs, in this order. PR 1 comes before 0.19.0's item 2 (`rfd` 0.18), so
the new dialog is checked on Windows from its first push.

**Runs:** you may push `wip/windows-checks` and `wip/release-wiring`, and run
`windows-checks.yml` and `release.yml` with `dry_run=true` on them. Never
push `main` or a tag; never run `release.yml` without `dry_run=true`. Delete
each branch when its PR is reported.

## PR 1 — every Windows check by machine (RFC §3.1)

- The reduced run A–I by machine, files opened through the real Open dialog
  (UI Automation; it is a native window). Check D recorded, not judged; check
  I must show markup as text; check H `not-run`, as in RFC-090 §12.4.
- The file dialog: open, cancel, Save As with a new name.
- The two measurements for RFC-080, recorded as results:
  - computed `font-size` with Windows' text scale at 100 % and at 150 %;
  - `forced-colors: active` under a contrast theme.
- The four contrast themes as screenshots, or the runner's equivalents; a
  missing theme named in the result.
- `RELEASE_CHECKLIST.md`: the reduced run on Windows says it is this job's,
  and how to read its results. No step asks the owner for anything.
- `docs` or `scripts/windows-checks/README.md`: the rule of RFC §3. Every
  item that changes something visible on Windows adds its check to this job,
  with a run that fails without the change.
- Proofs: check I red on a build that renders markup (a scratch patch, on
  the wip branch only); the dialog red on a build that cannot open. Say
  where a red build cannot be made.
- The job's time, and the split into a parallel job if it passes 30 minutes.

Report: `.git-exclude/review-request/091-windows-checks/README.md`

## PR 2 — publishing after one click (RFC §4)

- `release.yml`:
  - the `approve` job on the environment `release-approval`, needing
    `verify`, `package`, `linux` and `windows-checks`;
  - `release`, a new `crates` job and `publish` each need `approve`;
  - `publish` needs `crates`.
- `crates`:
  - runs on the environment `crates-io`, with `id-token: write` for that job
    only;
  - uses `rust-lang/crates-io-auth-action`, pinned to a commit;
  - publishes `omriss-core`, then `omriss-ui`, from the tag's tree, with
    `--locked`;
  - before each, asks crates.io whether that version exists, and skips it if
    so.
- `publish` (the Store): unchanged, except that it needs `crates`, and except
  the comment that says it is deferred. It still runs only when
  `STORE_PUBLISH` is `true`.
- `test-release-facts.sh`: RFC §5's wiring checks, each with mutations
  caught; the crates.io check's both cases with crates.io's answer faked.
- `RELEASE_CHECKLIST.md`: crates.io and the Store are `release.yml`'s; the
  owner's part is the click; the "can authenticate" check reads the
  environments and the trusted publisher, not a local token.
- Do not create or change GitHub environments or settings: list what the
  owner must set, exactly, in the report. The architect turns it into the
  owner's one-time guide.
- A dry run from the wip branch: `approve` and everything after it skipped.

Report: `.git-exclude/review-request/091-publishing/README.md`

Gates, each PR: `check-workflows.sh`, `test-release-facts.sh`, `check-rfcs`,
and the run links.

**PR 1 and PR 2 accepted and pushed (2026-12-07; RFC §7).**

## PR 3 — a dry run of a released tag

Found by the architect's dry run from `main` (`47738115232`): `verify` refuses
any dry run when `[Unreleased]` is empty. That happens right after every
release. So between a release and the next entry, the release workflow
cannot be rehearsed, even with `tag` set to the tag just released.

- `release-facts.sh changelog`, in a dry run: **when the ref is an existing
  bare-semver tag, check that tag's dated section as strictly as a real run
  does.** Otherwise, as today, `[Unreleased]` must have notes.
- The same for the metainfo `<release>` check, if it has the same rule.
- Tests: a dry run of a released tag with an empty `[Unreleased]` passes; a
  dry run of a branch with an empty `[Unreleased]` still fails; a real run is
  unchanged. Mutations, each caught.
- Proof: a dry run from `main` with `tag=0.18.1`. Every job up to
  `windows-checks` is green, and `approve` and everything after it is
  skipped. Give the link.

Report: `.git-exclude/review-request/091-dry-run-tag/README.md`
