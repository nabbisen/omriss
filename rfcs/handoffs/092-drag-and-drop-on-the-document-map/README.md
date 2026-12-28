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
