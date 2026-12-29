# Handoff: RFC-090 — Text Fields the Page Owns While the User Types

Related RFC: `../../proposed/090-text-fields-the-page-owns-while-typing.md`

Lifecycle status: inherited from RFC-090.

**File integrity: before everything else that is not yet done.** From Task
031. Typing at a normal pace on a busy machine loses letters or moves them,
and Save says "Saved".

Reports: PR 1–3 `.git-exclude/review-request/090-fields/README.md` (accepted); PR 4 `.git-exclude/review-request/090-fields-2/README.md` (accepted); PR 5 `.git-exclude/review-request/090-fields-3/README.md` (accepted); PR 6 `.git-exclude/review-request/090-windows-checks/README.md` (pushed, not yet running); PR 6 round 2 `.git-exclude/review-request/090-windows-checks-2/README.md` (accepted); **PR 7** (recorded findings, 0.19.0 item 7) `.git-exclude/review-request/090-findings/README.md`

Files:

- `task-breakdown-pr-plan.md` — the PRs, constraints, gates and proofs

## 0.20.0 item 1: every engine chord the harness sends is checked for its effect (RFC-090 §23, decision 2; 2026-12-28)

`gui_key` checks the effect of Ctrl+A, Ctrl+End and Ctrl+Home everywhere, not only in the release
script. A key that did nothing fails the test at that key, with the chord named. The checks:
- Ctrl+A: the selection covers the field;
- Ctrl+End: the caret is at the end;
- Ctrl+Home: the caret is at the start.

Read each through the page, as the release script does. Red proof: the `--drop-ctrl-end` build fails at
the chord, not later. The full GUI suite stays green.

Report to: `.git-exclude/review-request/090-chord-check/README.md`

## 0.20.0 item 1b — chords in scripts about something else; the miss count (RFC-090 §24; 2026-12-29)

Item 1 accepted (review 144). Scripts whose subject is not a chord use `gui_key_retry` (at most three
presses, each miss logged). `regress-chords.sh` stays strict, and `gui_key` never retries. Every suite run
prints its chord misses, script by script.

Report to: `.git-exclude/review-request/090-chord-retry/README.md`

## Investigation — `late-delay`'s `reload` case (RFC-090 §24.1; 2026-12-29; holds the tag)

Item 1b accepted (review 147). Explain why the caret stays at 10 of 11 in `regress-late-typing.sh`
(`OMRISS_LATE=delay`), case `reload`. Is it the page's state, the engine's or omriss's? Run it on
`0ecf3bc` and on today's head, quiet and loaded. Do not change product code. Report the cause, with a
build that shows it on demand. If text can be lost or misplaced, say so first.

Report to: `.git-exclude/review-request/090-reload-caret/README.md`

## Item 1c — the next chord failure carries its own evidence (RFC-090 §24.2; 2026-12-29)

The investigation is accepted (review 150). When `gui_key_retry` gives up, its failure message includes:
- the page's last 20 `LATELOG` lines (when the build has them);
- the XKB base, latched and locked modifiers;
- the window that has focus, according to the X server and to the compositor.

The retry count stays as it is. The `--drop-ctrl-end` build shows the message. This does not hold the tag.

Report to: `.git-exclude/review-request/090-chord-evidence/README.md`
