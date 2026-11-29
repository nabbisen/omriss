# RFC-088 — Task Breakdown and PR Plan

Related RFC: `../../proposed/088-text-area-input-that-never-arrives.md`

Lifecycle status: inherited from RFC-088.

Constraints for every PR:
- `omriss-core` unchanged. The vendored crate is the only dependency change.
- All page scripts are constants, and data goes through the eval channel
  (RFC-060 §12; the eval guard holds).
- Messages are in both locales, never blaming the user, and say what to do.
- CHANGELOG per RFC-088 §4.

## PR 1 — the cause (§3.1)

- `vendor/dioxus-interpreter-js/`: the 0.7.9 crate with its licence, and one
  change. The conversion runs in chunks (for example 8 KB per
  `String.fromCharCode` call) in `src/js/native.js` and `src/ts/native.ts`, at
  both sites. Confirm that the crate's `build.rs` does not regenerate or
  hash-check the JS in a way the change breaks.
- `[patch.crates-io]` in the workspace `Cargo.toml`.
- `scripts/check-vendored.sh`: compares the vendored crate with the
  registry's 0.7.9 (from `~/.cargo/registry` or a `cargo download` step in CI)
  and allows exactly the recorded change. It also fails if the lockfile's
  Dioxus version no longer matches the vendored one. It runs in `ci.yml`'s lint
  job, with a deliberate break.
- The GUI regression (RFC-088 §7): 1 MB and 5 MB, plain file text and a
  section, synthetic `input` dispatch.
- The upstream issue draft: `.git-exclude/upstream/dioxus-event-base64.md`.
  The bug, the measurements, the minimal fix as a diff. For the owner to file.

## PR 2 — the guard (§3.2–§3.3)

- The constant page script; length and UTF-16 hash per mounted editable text
  area; the comparison at every commit point; recovery through the eval
  channel; refusal with the message.
- First, find every commit point by construction: every caller of the commit
  functions. List them in the report.
- Tests, with the PR 1 patch reverted in a scratch build so events are lost:
  - recovery: Save keeps the typed text;
  - refusal: with recovery made to fail, there is no "Saved" and the message
    shows;
  - the hash agrees on ASCII, Japanese, emoji and CRLF-normalised text.
- Measure the eval channel's read of a 10 MB and a 100 MB value, both its time
  and whether it arrives. Say whether recovery works at those sizes.

**PR 1 landed** (`85ce085`); **PR 2 landed** (`1ccf251`).

## PR 3 — closing

- RFC-088 §10: one function decides "saved"; the footer, status line, toolbar
  dot and title all ask it; nothing says "Saved" while a draft is pending. A
  test per indicator.
- `RELEASE_CHECKLIST.md`: on the release candidate, run
  `regress-large-input.sh 1 5`, and the refusal variant on a scratch build.
  Windows: type, Ctrl+S, reopen at about 1 MB; and at 100 KB in normal use,
  the lost-input message never appears.
- The CHANGELOG's Windows sentence is settled after the owner's check, or
  stated as unmeasured.

- Docs: anything that describes text editing limits.
- The owner's Windows check, written into `RELEASE_CHECKLIST.md`'s reduced run.

Gates, each PR: fmt, clippy `-D warnings` with `--locked`, `cargo test
--workspace --locked` and `cargo test` with both counts, `check-rfcs`,
`mdbook build docs`, `check-workflows.sh`, the wasm32 build, and Windows
clippy `-D warnings`.

**PR 3 landed** (`8a749d4`, `af037d0`).

## PR 4 — RFC-088 §11

- The status bar path: the directory part gives way, the file name is always
  whole. Two spans, no `direction` trick. Screenshot with a long path.
- The recovery message's English wording (§11.2).
