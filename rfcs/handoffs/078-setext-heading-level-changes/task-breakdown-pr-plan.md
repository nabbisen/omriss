# RFC-078 — Task Breakdown and PR Plan

Related RFC: `../../proposed/078-setext-heading-level-changes.md`

Lifecycle status: inherited from RFC-078.

## PR 1 — swap within two levels, refuse beyond with the real reason

Constraints:
- `omriss-core` only, plus the message catalog and the docs.
- **The title line is never touched** (§3.1, §6.2).
- No style conversion anywhere (§3.3).
- Line endings as found (RFC-084): a CRLF underline stays CRLF.

Work:
- H2 → H1 and H1 → H2 swap the underline character, keeping its length and
  any indentation or trailing spaces as found.
- H2 → H3 and beyond, and H1 → "H0": `Capability::Disabled` with §3.2's
  reason, in both locales. The Document Map shows it.
- RFC-065 §2.9's tests re-aimed per §4: a table in the report, old assertion
  beside new assertion, for each test.
- §5's cases, plus:
  - an underline with trailing spaces;
  - an underline indented by up to three spaces;
  - CRLF;
  - a setext heading as the last line without a newline;
  - a heading inside a list item or a block quote. If the operation is not
    offered there today, it stays not offered; say what happens.
- RFC-066: P2 holds over setext level changes. Show that the generator
  produces them (a count from a run).
- Mutations, each caught:
  - the title rewritten;
  - the underline length changed;
  - H3 allowed by conversion;
  - CRLF lost.
- `known-limitations.md` per §6.6; CHANGELOG.

Gates: fmt, clippy `-D warnings` with `--locked`, `cargo test --workspace
--locked` with its counts, `check-rfcs`, `mdbook build docs`, the wasm32
build, and Windows clippy `-D warnings`.

## Round 2 (2026-12-08)

Do RFC-078 §7 items 1–4. Item 1 (the postcondition) comes first; its test is the measured YAML input.
Item 3's capability rule is also what RFC-090 PR 7 round 2 relies on.
Report: `.git-exclude/review-request/078-setext-2/README.md`.

## Round 3 (2026-12-08)

Do RFC-078 §8 items 1–4. Item 1 comes first; its test is the measured quote input.
Report: `.git-exclude/review-request/078-setext-3/README.md`.

## Round 4 (2026-12-08; before the 0.19.0 tag)

Do RFC-078 §9 items 1–4.
Report: `.git-exclude/review-request/078-setext-4/README.md`.
