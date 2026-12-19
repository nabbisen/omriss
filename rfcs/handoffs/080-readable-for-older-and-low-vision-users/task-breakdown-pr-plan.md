# RFC-080 — Task Breakdown and PR Plan

Related RFC: `../../proposed/080-readable-for-older-and-low-vision-users.md`

Lifecycle status: inherited from RFC-080.

The six PRs are RFC-080 §11.2's table, in its order. Each one's report is
`.git-exclude/review-request/080-prN/README.md` (N = 1 … 6).

## For every PR

- Words are in both languages, and the interface word is "Colors".
- The layout check covers the PR's new axis. A size that fails is not offered (§11.1.1).
- The Windows checks run on a wip branch, with a red proof on the build before. Nothing is given to the
  owner to run.
- Mutations for each rule, each caught.

## PR 1 — measurement only

GNOME "Large Text" in WebKitGTK, on a private session: `devicePixelRatio`, computed font sizes, and a
screenshot. Report what it does; nothing is changed. The architect records it in RFC-080.

## PR 2 — text size

- Measure 125–200 % in the default window, with Windows at 100 % and 150 %. Report which sizes pass.
- Offer only those. Record the rest in `known-limitations.md`, as held for §5.6 (0.20.0).

## PR 5 — targets

Turn the layout check's target size from recorded to asserted, at §5.4.7's figures.

## PR 6 — icons

Each command gets a row in the report with its icon or "none", and the reason. Vendor only the icons used,
under RFC-089 §9.3.1.

Gates for each PR: fmt, clippy `-D warnings` with `--locked`, `cargo test --workspace --locked` with its
counts, a CRLF clone, `check-rfcs`, `mdbook build docs`, the wasm32 build, Windows clippy, the dependency
and notices checks, and `scripts/check-layout.sh`.

## Item 10, round 2 (2026-12-20; before the 0.19.0 tag)

Do RFC-080 §13 items 1–10, and the list of omriss-only terms in both languages (§13, §5.4.10).
Report: `.git-exclude/review-request/080-round-2/README.md`.
