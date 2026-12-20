# RFC-079 — Task Breakdown and PR Plan

Related RFC: `../../proposed/079-presentation-foundation.md`

Lifecycle status: inherited from RFC-079.

## PR 1 — `lang` and `dir` on `<html>` (§3.1, §7.6)

- `Locale::direction()` returns `ltr` for both locales today.
- `document.documentElement.lang` and `dir` are set at start, and again when the locale changes.
- A level 2 test: each locale, and a switch between them.
- The Windows checks read both attributes from the real WebView2 page, in each locale. On the build
  before the change, they fail.
- Orca on Linux, once per locale. Record what it says; this is your level-3 spot check (§7.7).
- The GUI harness detects a new `WebKitWebProcess` core dump directly (RFC-087 §10; ROADMAP item 8).

Report: `.git-exclude/review-request/079-lang-dir/README.md`

## PR 2 — the layout check (§3.3, §7.2–§7.5)

- The spike's prototype becomes the check:
  - `dioxus-ssr` is a **dev-dependency** of the `omriss` crate only; check its licence and
    `askama_escape`'s against the policy;
  - a `cfg(test)` hook in `App` reaches each view by real commands;
  - text areas get their text;
  - the height is padded;
  - the inline measurement script is read back with `--dump-dom`.
- **Assert mode** is a CI job on `ubuntu-latest`. **Compare mode** compares the merge base's CSS with the
  change's, in one run.
- The allow-list has a reason per entry.
- Target size is **recorded**, not asserted (§7.3).
- The views of §7.4. Dialogs, the notice and the hidden Map are compared with the desktop's structure.
- On Windows, the same measurement script runs in the real WebView2 on the views the checks open (§7.5).
- **Red proofs** for each assertion: a wide toolbar, a notice that cannot wrap, a button wider than its
  dialog, clipped text, and spacing that breaks. Each is a test of the check, not only a printed line.

Report: `.git-exclude/review-request/079-layout-check/README.md`

## PR 3 — one CSS pass (§3.2, §7.1)

- The root is 100 %, and the body is `0.875rem`.
- Type, spacing and control sizes are in `rem`. Borders and hairlines stay in `px`.
- Physical sides become logical ones.
- Colours stay tokens.
- **Compare mode shows that no box moved**, with tolerance 0. A tolerance, if one is needed, is at most
  0.05 px, stated with the value that needed it.
- A source test: no `font-size` in `px`, and no physical `left` or `right` in `style.css`. The allow-list
  has its reasons.
- Splitting `style.css` by area is your call; record it.

Report: `.git-exclude/review-request/079-css-pass/README.md`

Gates for each PR: fmt, clippy `-D warnings` with `--locked`, `cargo test --workspace --locked` with its
counts, a CRLF clone, `check-rfcs`, `mdbook build docs`, the wasm32 build, Windows clippy, the dependency
and notices checks, and the Windows checks on a wip branch.

## PR 4 — the user's text, every length, compare mode (§8)

Do RFC-079 §8 items 1–3.
Report: `.git-exclude/review-request/079-pr4/README.md`.

## PR 4, round 2 (2026-12-20; before the 0.19.0 tag)

Do RFC-079 §9 items 1–3.
Report: `.git-exclude/review-request/079-pr4-2/README.md`.

## PR 4, round 3 (2026-12-20; before the 0.19.0 tag)

Do RFC-079 §10 (the visible words of three fields).
Report: `.git-exclude/review-request/0190-last/README.md`.

## PR 4, round 4 (2026-12-21; before the 0.19.0 tag)

Do RFC-079 §11 items 1–4 and the Japanese spacing.
Report: `.git-exclude/review-request/0190-final/README.md`.
