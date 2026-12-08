# RFC-078: Setext Heading Level Changes

**Project:** omriss — Omriss Editor
**Milestone:** M16 — 0.19.0 (moved from 0.18.0 by the owner's decision of 2026-11-29)
**Status.** Proposed
**Document type:** Detailed RFC design
**Primary audience:** Architect, Rust developer, UI/UX designer
**Depends on:** RFC-053, RFC-065
**Related RFCs:** RFC-004, RFC-066, RFC-071

---

## 1. Summary

Setext headings — underlined with `===` or `---` — cannot be promoted or
demoted at all. This RFC makes the safe half of that capability work and
refuses the rest **for the real reason, stated to the user**.

**Source:** known-limitations schedule audit, 2026-11-03. Architect's analysis
accepted by the owner the same day.

## 2. The documented reason is not the real one

`known-limitations.md` says:

> ATX headings use a simple prefix change (`##` → `#`); Setext headings require
> replacing the underline character on a different line, which creates a more
> complex source range replacement.

That is an implementation-difficulty argument. It is also beside the point.

**The real constraint is that setext has only two levels.** `===` is H1, `---`
is H2, and there is no setext H3. That splits the feature cleanly in a way the
current all-or-nothing refusal does not:

| Operation | What it takes | Risk |
|---|---|---|
| H2 → H1, H1 → H2 | swap the underline character on one line | **none beyond an ATX prefix change** — no punctuation is synthesised, no boundary is crossed, the user's chosen style is preserved |
| H2 → H3 and beyond | rewrite `Title\n---` as `### Title` | **rewrites how the user wrote their heading** |

Today both are refused. The first refusal is not justified by anything.

## 3. Design

### 3.1 Within two levels: swap the underline

Promote H2 → H1 replaces the `---` run with `===`; demote H1 → H2 does the
reverse. **The run's length is preserved** — a heading underlined with twelve
dashes comes back with twelve equals signs. CommonMark ignores the length, so
this is pure fidelity to what the user typed, and it costs one `repeat`.

Nothing else on the line changes. In particular the **title line is not
touched**, which §5 turns into a test.

### 3.2 Beyond two levels: refuse, and say why

`Capability::Disabled { reason }` (RFC-053) already exists for this. The reason
must name the actual cause:

> Setext headings have only two levels. Going further would rewrite this
> heading in `#` style.

Today the user gets a refusal with no explanation, which teaches them nothing
and reads as a bug.

### 3.3 Style is never converted as a side effect

Converting `Title\n---` into `### Title` changes how the user wrote their
document. It must never happen as a consequence of asking for Demote.

If such a conversion is ever offered it is **its own action**, named for what it
does ("Convert to `#` style"), chosen deliberately. RFC-071 exists because
silent structure changes are the thing this project refuses to do to people's
files; silently restyling a heading is the same category.

## 4. What this changes about RFC-065 §2.9

**Read this before touching the tests.**

RFC-065 §2.9 fixed `promote`/`demote` overwriting a setext title whose text
begins with `#`. The fix was to refuse setext headings properly, and
`structural_ops_hash_word_promote.rs` asserts that refusal.

Under this RFC, promoting a setext **H2** no longer refuses — it swaps the
underline. So two of those tests change meaning:

| Today | Under RFC-078 |
|---|---|
| `promote` of a setext `#x` is refused and changes nothing | `promote` of a setext **H2** `#x` **succeeds**, swapping `---` → `===`, and **the title `#x` is byte-identical afterwards** |
| `demote` likewise refused | `demote` of a setext **H1** `#x` succeeds the same way |

The invariant those tests were written to protect — **a level change must not
touch the title text** — is unchanged and becomes the stronger assertion. The
refusal case remains for levels beyond two.

A test that is weakened rather than re-aimed would silently give back §2.9's
defect. That is the failure mode this section exists to prevent.

## 5. Validation and test plan

- H2 → H1 and H1 → H2 on a setext heading: the title line is **byte-identical**
  and only the underline changed.
- The underline's length is preserved.
- A setext heading whose title starts with `#`, `#x`, survives a level change
  unchanged — RFC-065 §2.9's case, re-aimed per §4.
- H2 → H3 is refused, and the reason reaches the UI.
- An ATX heading's behaviour is unchanged, including the indented `  ## x` case
  Task 023 pinned.
- RFC-066's P2 title-multiset clause holds across setext level changes; the
  generator already emits setext headings and leading-`#` titles.

## 6. Acceptance criteria

1. Promote and demote work for setext headings within H1/H2.
2. The title text is never modified by a level change.
3. Refusals beyond two levels carry the §3.2 reason.
4. No implicit style conversion exists anywhere in the code.
5. RFC-065 §2.9's tests are re-aimed, not weakened (§4).
6. `docs/src/known-limitations.md` is rewritten: the entry survives only for
   the beyond-two-levels case, with the true reason.

## 7. PR 1 reviewed: round 2 (2026-12-08)

Commit `c927b46` was reviewed and is **not yet accepted**. The swap, the title bytes, CRLF, undo and the
list-item continuation case are right. One input loses a heading; that comes first.

1. **A level change must never change how the document is read.** The outline enables YAML metadata
   blocks, and pulldown-cmark accepts one anywhere in the document.
   - Example (measured): in `# A\n\n---\nnote\n\nTitle\n===\n`, demoting `Title` returns `Ok`, the new
     `---` closes the earlier `---`, and `Title` leaves the outline.
   - **Decision: a postcondition on every level change, ATX and setext.** The edited source is re-indexed.
     The change is kept only if the new outline has the same nodes, the same titles, and every level
     moved exactly as intended. Otherwise it is refused with `UnsafePreservation` and nothing is written.
   - The words: "That change would make omriss read part of your document differently, so it was not
     made. Your document is as it was."
   - The reviewer's input is a test, and so is a pluses (`+++`) variant if one can be built.
2. **Line ends are found by all three line endings.** `level.rs` and `setext_underline_run` split on `\n`
   only. A file with lone `\r` (which `newline.rs` supports) gets the list-or-quote refusal, which is false.
   They use the newline module's line ends.
3. **The Document Map's capability is the operation's own preflight**, run over the node and its subtree.
   There is one rule, not two copies.
   - Today the Map offers a demote that refuses for a child (`> C\n> ---` under the node).
   - It also offers "move in" on an H3 with an H6 descendant (RFC-090 §13).
   - A test: for every node of a set of generated documents, the capability says yes exactly when the
     operation succeeds.
4. **A heading inside a list item or a block quote** keeps its in-place level change. **A change that would
   move text out of its container is refused**, with the list-or-quote words.
   - Today promoting `Inner` in `# P\n\n- item\n\n  Inner\n  ---\n  text\n\n## Sib\n` relocates it, and
     `text` leaves the list. ATX headings had the same flaw before this RFC.
   - The index records whether a heading is inside a container. The CHANGELOG says what changed for ATX.
5. **Kept as built:**
   - the reason's wording (en and ja);
   - the continuation case `- item\n\n  Inner\n  ---` is offered (correct by CommonMark);
   - the `markdown_node_capabilities` signature change.

Handoff: `rfcs/handoffs/078-setext-heading-level-changes/task-breakdown-pr-plan.md` ("Round 2").

## 8. Round 2 reviewed: round 3 (2026-12-08)

`dc2dc00` is **not yet accepted**. The postcondition, the three line endings, `in_container` and the shared
first half are right. One move still takes a heading out of its quote.

1. **A promote that relocates still takes a neighbouring heading out of its container.**
   - Measured: in `# P\n## C\ntext\n> ## D\n# Q\n`, promoting C gives `# P\n## D\n# C\ntext\n> \n# Q\n`. D
     leaves the quote, and an empty `>` is left behind.
   - A section's range ends at the next heading's `#`, after that heading's `> ` or `- `. The postcondition
     compares only `(level, title)`.
   - **Decision:** the postcondition compares `(level, title, in_container)`. Relocation is also refused
     when a heading at either seam (the range's end, or the destination's) is in a container.
   - The generator gains `> ##` and list ATX lines. This input is a test.
2. **The subtree is found from `children`** (or by `full_range` containment), not by a filter over the whole
   outline with a path built per candidate. The capability runs for every row on every revision, so it must
   be linear.
3. **The Map is exact: an open row menu runs the whole operation on a copy** (gap 1, option b). For each
   level change it offers, it runs the operation with the postcondition, once per menu and document revision.
   Rows keep the cheap first half, so nothing is re-indexed per row. A change the menu offers is then a change
   that is made.
4. **Words that are true:** `reads_differently` is said only for the postcondition. Merge's refusals
   (`delete_split_merge.rs`) keep words of their own. The CHANGELOG does not say "never changes how the rest
   of your document is read" beyond what the postcondition checks. The report's claims about Rename, Delete
   and `+++` are corrected in the next report.
5. The new Japanese was read by the architect, and one sentence was reworded (`d7fc2f6`).

Handoff: `rfcs/handoffs/078-setext-heading-level-changes/task-breakdown-pr-plan.md` ("Round 3").

## 9. Accepted; round 4 before the tag (2026-12-08)

**Accepted:** `dc2dc00` and `306da20`.
- No promote or demote changes the outline, or a heading's container, and still passes.
- The seams are refused only where a container is.
- The open menu is exact, and its cache cannot serve a stale answer: revisions only go up, and each document
  has its own session.

**Round 4, before the 0.19.0 tag:**

1. **The postcondition also compares link reference definitions.** The map from label to destination
   (the first definition wins) must be equal before and after.
   - Measured by reading: promoting C in
     `# P\n## C\n[x]: /c\n## D\n[x]: /d\nsee [x]\n# Q\n` puts D's definition first, so every `[x]` goes to
     `/d`. This is a test.
   - The same check runs for **every structural operation that moves text**: move up, move down and the
     relocating level changes. Moves had the same flaw before RFC-078.
2. **Linear, really:** a row's place among its siblings comes from `ordinal`, not a scan of the parent's
   children (`sibling_neighbors`, `has_following_sibling`). The linear test gains one heading with 10 000
   children.
3. **A row menu whose node no longer resolves closes.** It does not show the capabilities from when it
   opened.
4. The CHANGELOG's heading claims only what is compared.
5. **Recorded, not built:** `in_container` is a bool, so a move from one quote into another would not be
   seen by the postcondition alone. The seam rule makes that unreachable.

## 10. Round 4 accepted: RFC-078 done for 0.19.0 (2026-12-09)

`e6a042c` is accepted:
- every move and level change keeps where each link reference label leads;
- a row's place comes from its ordinal (one heading with 10 000 children: 256 ms → 31 ms);
- a menu whose node is gone closes;
- the open menu also dry-runs move up and move down, so an enabled "Move up" is a move that is made
  (declared, and right by §8.3).

**Recorded, not built:**
- the refusal's words stay general (the user guide says what to do);
- hover titles and doubled footnote definitions are not compared;
- Delete, Join and Rename are not moves, and are the user's own change of text.
