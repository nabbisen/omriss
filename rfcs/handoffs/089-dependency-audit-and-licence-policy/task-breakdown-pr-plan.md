# RFC-089 §9 — Task Breakdown and PR Plan

Related RFC: `../../done/089-dependency-audit-and-licence-policy.md`

Lifecycle status: inherited from RFC-089.

Constraints for every PR:
- The licence policy is not changed: no licence is added to the allow list.
- `omriss-core` and `omriss-ui` behaviour is unchanged.
- Every new check has a deliberate break that fails it, shown in the report.

## PR 1 — third-party notices (§9.1)

- `about.toml` and `about.hbs` (or the equivalent template) at the root.
  `THIRD-PARTY-LICENSES.md` is generated and committed.
- Coverage, proven rather than assumed:
  - list the crates in the file;
  - diff that list against `cargo metadata`'s normal (non-dev, non-build)
    dependency graph for the Linux, Windows and macOS targets;
  - say which tool or flag makes the two agree.

  The vendored `dioxus-interpreter-js` must be in it.
- CI, lint job: regenerate the file and `diff`. The failure message gives the
  regenerate command. Break: change one line of the file.
- `check-deny-policy.sh`: about.toml's accepted list equals deny.toml's allow
  list. Break: add one licence to one side only.
- Packaging:
  - `build-linux-tarball.sh` installs the file beside `LICENSE`;
  - `release.yml`'s "Stage MSIX layout" copies `LICENSE` and the file into
    `staging/`;
  - a check fails a tarball or MSIX staging folder that lacks either one.
    Break: remove one of them.

  Confirm, by listing every file in the tarball and the MSIX staging folder,
  that nothing else third-party is shipped (fonts, scripts, images).
- `scripts/test-release-tag-commit.sh` (§9.1.7):
  - derive the versions from the files, not hard-coded;
  - run it against copies in both states (before a tag commit; after one,
    simulated as 0.19.0) and show both pass;
  - show it fails when the script it tests is broken (its existing mutation
    case).
- Docs: `SECURITY.md` (where the dependency statement lives) names the file.
  `RELEASE_CHECKLIST.md`: the file is in both packages.
- CHANGELOG under [Unreleased].

## PR 1b — the decisions on PR 1 (§9.3)

PR 1 is accepted and pushed. This follow-up:
- the Rust standard library section (§9.3.2), with its guard and a break that
  fails it;
- the placeholder copyright line replaced by the sentence (§9.3.3);
- regenerate, `--check`, self-test; mutations for both.

Report: `.git-exclude/review-request/089-notices-2/README.md`

## PR 2 — `rfd` 0.18 (§9.2)

- The update; the three zbus ignores removed from `deny.toml`; `audit.sh` and
  `cargo deny check` pass with no new ignore.
- `rust-version`:
  - the app crate is set to 1.92;
  - a CI job builds `omriss-core` and `omriss-ui` with 1.88 (`rustup
    toolchain install 1.88`; `cargo +1.88 check -p omriss-core -p omriss-ui
    --locked`);
  - if 1.88 fails today, stop at that point and report the lowest version
    that passes.
- §9.2.3, measured on Linux, each case with what the user sees:
  - the portal;
  - no portal (`xdg-desktop-portal` stopped);
  - no portal and no zenity.

  Say whether rfd 0.18 lets omriss tell "could not open" from "cancelled".
  If it does, build the message (both locales, never blaming, saying what to
  do) and rewrite the `known-limitations.md` entry. If it does not, stop and
  report the options.
- Windows: clippy `-D warnings` for the Windows target. `filter_tests.rs`
  passes unchanged.
- `RELEASE_CHECKLIST.md`: the owner's mid-release run opens and saves through
  the new dialog (Open, Save As with the default extension, Cancel).
- `PLATFORMS.md`: the Linux dialog line says what 0.18 actually uses.
- CHANGELOG.

Gates, each PR: fmt, clippy `-D warnings` with `--locked`, `cargo test
--workspace --locked` with its counts, `check-rfcs`, `mdbook build docs`,
`check-workflows.sh`, `check-deny-policy.sh`, `audit.sh`, the wasm32 build,
and Windows clippy `-D warnings`.

**PR 1b accepted and pushed (2026-12-05; RFC §9.4).**

## PR 1c — the standard library's own notices (§9.4)

- The tarball and the MSIX staging copy
  `$(rustc --print sysroot)/share/doc/rust/COPYRIGHT-library.html` from the
  toolchain that built the binary.
- `release-facts.sh package` requires it; `test-release-facts.sh` gets the
  cases.
- The notices' standard-library section names the file.
- Run the release dry run's package jobs logic locally where possible, and
  say what only CI can prove.

Report: `.git-exclude/review-request/089-notices-3/README.md`

**PR 1c accepted and pushed (2026-12-05; RFC §9.5).**

## PR 1d — the standard library's gap closed, and guarded (§9.5)

- The standard-library section names `addr2line` and `object` (std's
  versions) with their licence and copyright lines, pinned by SHA-256. The
  same for `libm`, if the guard finds it uncovered; say which way it went.
- The guard: in the lint job, with the `rust-src` component, compare
  `library/Cargo.lock` with what `COPYRIGHT-library.html` and our section
  cover. Any crate covered by neither fails, naming itself. A different
  version of a crate we list counts as covered when the licence text is the
  same.
- Breaks:
  - remove `addr2line` from the section;
  - add a fake crate to a copy of the lock file;
  - make the `miniz_oxide` text differ.
- Say what the guard does on Windows (MSVC), where std links fewer crates:
  one list for all targets is acceptable if it errs on the side of more.

Report: in the 0.18.1 candidate's second report (`.git-exclude/review-request/0.18.1-rc-2/README.md`).

**PR 1d accepted and pushed (2026-12-05; RFC §9.6).**

## PR 1e — the guard where the release is built (§9.6.3)

- `release.yml`'s `verify` job installs `rust-src`, runs
  `check-std-notices.sh`, and publishes `rustc --version` as a job output.
- The `linux` and `package` jobs fail if their own `rustc --version` differs
  from it, saying so.
- The checklist line PR 1d added goes.
- `check-workflows.sh` passes. A dry run proves it; the architect runs it.

Report: `.git-exclude/review-request/0.18.1-rc-3/README.md`

**PR 2 accepted and pushed (2026-12-07; RFC §9.8).**

## PR 2b — a dialog that never opened is said (RFC §9.8) — accepted (§9.9)

- One function wraps every `rfd` call (Open, Save As, any other), timing it.
  "No file" in under 300 ms is `DialogDidNotOpen`; otherwise `Cancelled`. The
  limit is one named constant. The clock is injectable for the tests.
- The status-line messages of §9.8, en and ja, with the Linux sentence on
  Linux only. With Save As, "nothing was saved" and "your text is still here".
- Nothing else changes: a cancel still says nothing, as today.
- `known-limitations.md`, `PLATFORMS.md` and the CHANGELOG entry: narrowed to
  what remains. A dialog that fails slower than the limit still looks like a
  cancel.
- Tests:
  - a fake dialog answering at 5 ms gives the message, and at 2 s gives
    none;
  - Save As's message says nothing was saved;
  - every `rfd` call site goes through the wrapper, by a source test.
- Mutations, each caught: the wrapper bypassed at one call site; the limit
  ignored.
- Linux proof: `measure-file-dialog.sh`.
  - No portal and no `zenity`: the message appears, for Open and for Save As.
  - With the portal: Escape shows nothing.

  Screenshots.
- Windows: the dialog cannot be made to fail on the runner. Say so. The
  existing dialog checks must stay green: a real cancel there says nothing.

Report: `.git-exclude/review-request/089-dialog-did-not-open/README.md`
