# RFC-081 — Task Breakdown and PR Plan

Related RFC: `../../proposed/081-keyboard-compatibility-and-quick-actions-utility.md`

Lifecycle status: inherited from RFC-081.

Constraints for the slice:
- **No key is added, removed or moved.** The behaviour of every existing key
  on QWERTY is byte-for-byte the same. Prove it with a table test over every
  (code, key, modifiers) the old `interpret_code` accepted.
- Undo stays the application's (0.18.0 D.1 and E.1). The `beforeinput`
  guard, `act_on_history` and the history keys' tests are unchanged.
- `focus.rs` and RFC-059 §12 are unchanged, apart from what §8.7 needs.

## PR 1 — one command type, one dispatcher (§8.1–§8.4)

- The `Command` enum and the registry keyed by it, in `omriss-ui`.
- `dispatch(Command)` replaces `dispatch_command` and `dispatch_palette`.
  There is no wildcard. List every arm of both old functions, and where each
  one went.
- Quick Actions executes a `Command`. It does not list itself (§8.4).
- A test: every listed command runs its handler, and none is a no-op. For
  each one, show the observable change. Back, Forward and "Up one level" from
  Quick Actions must each be shown working in a GUI run.
- Mutations:
  - an `_ => {}` arm;
  - a listed command with an empty arm;
  - a Quick Actions entry pointing at another command.

## PR 2 — the binding table and letters by the printed key (§8.5–§8.9)

- The table: letters and named keys. `interpret` generated from it.
- Unit tests per layout, using real (code, key) pairs:
  - QWERTY;
  - QWERTZ: the key labelled Z undoes, the one labelled Y redoes;
  - AZERTY: the key labelled Z (physical KeyW) undoes, and the key at
    physical KeyZ (labelled W) does nothing;
  - JIS;
  - Russian and Arabic: fall back to the physical code;
  - Dvorak.
- Composition (§8.7): a keydown with `is_composing` triggers no command. Test
  it, and check it in a GUI run with an input method on Linux if one can be
  driven. Otherwise say so, and it goes to the owner's JIS step.
- Derived labels (§8.8): ⌘ on macOS, Ctrl elsewhere. The registry's
  hand-written `shortcut` strings are deleted.
- The reference-page agreement test (§8.9), and a break that fails it.
- `RELEASE_CHECKLIST.md`, the owner's mid-release run: on the JIS keyboard,
  Ctrl+Z, Ctrl+Y, Ctrl+S and Ctrl+P; with the Japanese input method
  composing, Enter and Ctrl+Z belong to the input method.
- CHANGELOG: "Shortcuts follow the letter printed on the key" (users of
  QWERTZ and AZERTY will notice).

Gates, each PR: fmt, clippy `-D warnings` with `--locked`, `cargo test
--workspace --locked` with its counts, `check-rfcs`, `mdbook build docs`,
`check-workflows.sh`, the wasm32 build, and Windows clippy `-D warnings`.

## Round 2 (2026-12-08)

Do RFC-081 §9 items 1–6. Item 5 is measured first on the Windows runner, and the measurement is reported.
Item 7 is `known-limitations.md` only (Korean).
Report: `.git-exclude/review-request/081-binding-table-2/README.md`.

## The rest: 0.19.0 item 11 (RFC-081 §11)

Three PRs, in RFC-081 §11.2's order. Each one's report is
`.git-exclude/review-request/081-restN/README.md` (N = 1 … 3).

### PR 1 — the key study (no key changes)

- Fill §11.3: one row per candidate and existing key in §11.1.3, with evidence for each column.
- Windows layouts (QWERTY, QWERTZ, AZERTY, JIS, Arabic) and Sticky Keys are measured by the Windows
  checks. GNOME on a private session.
- Screen readers' keys are taken from their published lists, with the source and its date.
- Recommend a decision for each row. The architect decides.

### PR 2 — Quick Actions as the help utility

Do §11.1.5–7 and §3.3, §3.3a.

### PR 3 — moving between areas and the study's keys

Do §11.1.4, 8, 9, 10, and §3.4, with the keys the architect decided from PR 1: **RFC-081 §12.1, §12.2
and §12.4.** Ctrl+, binds once item 9's dialog exists. The text-size keys follow the set-or-none rule in
§12.1, and need item 10's sizes.

### Before PR 2 — the GUI harness on Xwayland 26 (§12.5)

A small PR of its own, first. Report: `.git-exclude/review-request/081-harness/README.md`.

Gates for each PR: fmt, clippy `-D warnings` with `--locked`, `cargo test --workspace --locked` with its
counts, a CRLF clone, `check-rfcs`, `mdbook build docs`, the wasm32 build, Windows clippy, the dependency
and notices checks, `scripts/check-layout.sh`, and the Windows checks with red proofs. Nothing is given to
the owner to run.

## Item 11, round 2 (2026-12-20; before the 0.19.0 tag)

Do RFC-081 §13 items 1–9.
Report: `.git-exclude/review-request/081-round-2/README.md`.

## Item 11, round 3 (2026-12-20; before the 0.19.0 tag)

Do RFC-081 §14 (the late key F13).
Report: `.git-exclude/review-request/0190-last/README.md`.
