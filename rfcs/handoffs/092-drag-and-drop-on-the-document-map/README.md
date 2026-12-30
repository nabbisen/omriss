# Handoff: RFC-092 — Drag and Drop on the Document Map

Related RFC: `../../proposed/092-drag-and-drop-on-the-document-map.md`

Lifecycle status: inherited from RFC-092.

0.20.0 item 3 (owner approval, 2026-12-09).

## PR 1 — the core operation (RFC-092 §3, §4; 2026-12-28)

`move_section_to(id, target, position, revision)` is a pure text function, beside `level_change_text` and
`moved_text`. It must give:
- §3's levels and places;
- no-op drops that write nothing;
- one section per drop;
- Markdown only;
- §4's postcondition, with the intended outline and the link labels, and `ReadsDifferently` otherwise;
- the existing refusals, in their words;
- one undo step.

Validation is §8's Level 1. Use generated documents (ATX and setext, containers, duplicate link
definitions) over every (S, T, position). The dry run and the operation must agree. One undo must restore
the exact bytes, CRLF and lone CR included. Include mutations for each rule.

No UI in this PR. The Map still discards the drag event.

Before building, read `dioxus-swdir-tree` 0.9.3's drag API (RFC-092 §2) and report anything that
differs. Stop if it changes §3.

Report to: `.git-exclude/review-request/092-pr1-core/README.md`

## PR 2 — the Map's drop (RFC-092 §5–§8, §11; 2026-12-29)

PR 1 accepted (review 145). Wire the drop as §5–§7 and §11 D1–D5 say. Write the notes for
`dioxus-swdir-tree` (D2–D5) under `.git-exclude/upstream/`. Run §8 Level 2, the Linux GUI check and the
Windows check, each red on a build that discards the drop.

Report to: `.git-exclude/review-request/092-pr2-map-drop/README.md`

## PR 2b — the user's titles keep their own language in the drop's words (RFC-092 §12 item 4; 2026-12-29)

PR 2 accepted (review 149). The drop's caption, its live region and the status line render the titles
through `SentenceText` (`lang=""`, RFC-079 §9). The status line learns to carry pieces. Add a test that the
titles are `lang=""` and the words around them are not, on Linux and in the Windows `pagelang` check.

Report to: `.git-exclude/review-request/092-pr2b-lang/README.md`

## Item 2c — every sentence that holds the user's text (RFC-092 §12.1; RFC-079 §9; 2026-12-29)

PR 2b accepted (review 152). Audit every `t_args` call whose argument can be the user's text, and move each
to `t_pieces`/`SentenceText`. Add a source test that fails on a new one. List what you found, including
the ones that are the interface's own words and why. This does not hold the tag.

Report to: `.git-exclude/review-request/092-sentence-audit/README.md`

## Item 2d — a language's own name in its own language (RFC-092 §12.2; RFC-079 §9; 2026-12-29)

Item 2c accepted (review 154). Add a piece kind that carries a language tag. Use it for every language's
own name: the Settings language choices and "Same as my computer (currently: …)". Extend
`sentence_rules.rs` or add a test, and read it in the Windows `pagelang` check (en and ja), red on the
build before. This does not hold the tag.

Report to: `.git-exclude/review-request/092-language-names/README.md`

## Defect: Esc does not cancel the next drag after a release outside (RFC-092 §12.4; 2026-12-30) — FIRST

Found in RFC-080 PR 2 (review 165); present on today's build. §12.4 has the order:
- find the state an outside release leaves behind;
- fix it in the drag's state machine;
- Level 1 for every ending followed by an Esc-cancelled drag;
- the GUI script red on today's build;
- a mutation.

It blocks the 0.20.0 tag.

Report to: `.git-exclude/review-request/092-esc-after-outside-release/README.md`

