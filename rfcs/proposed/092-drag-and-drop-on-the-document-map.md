# RFC-092: Drag and Drop on the Document Map

**Project:** omriss — Omriss Editor
**Milestone:** 0.20.0 (M17) (owner approval, 2026-12-09)
**Status.** Proposed
**Document type:** Feature design
**Primary audience:** Architect, implementation team, QA engineer
**Depends on:** RFC-049 (the Document Map's structural editing), RFC-024 (moves), RFC-023 and RFC-078
(level changes and their postcondition), RFC-090 §13–§16 (the row menu's first half, late typing)
**Related RFCs:** RFC-060 (`dioxus-swdir-tree`), RFC-086, RFC-087, RFC-091 §3.2 (a Windows check per item)

---

## 1. Summary

A section can be moved by dragging its row in the Document Map and dropping it **before** a row, **after**
a row, or **inside** a row as its last child. Its level follows from where it lands. The drop is one
change, one undo step, made only if the document comes out as intended, and it is refused with a reason
the user can read before letting go.

RFC-049 §open question 1 left drag and drop "after menu-based movement is stable". As of 0.19.0 it is:
the row menu's moves are exact, are found by position across a commit, and keep late typing (RFC-078 §10,
RFC-090 §16). The owner asked for drag and drop on 2026-12-09, as an omriss-like way to think about the
structure of a text.

## 2. What exists

- `dioxus-swdir-tree` 0.9.3 (Apache-2.0), the Map's tree, already has the gesture:
  - `ItemDragMsg` (`Pressed`, `Entered`/`Exited(target, position)`, `Released`, `Cancelled`) is made from
    mouse events, not HTML5 drag and drop, so it behaves the same in WebKitGTK and WebView2.
  - `ItemDragOutcome::Completed { sources, target, position }` reports the drop, with
    `DropPosition::{Before, Into, After}`. The widget changes nothing itself; the host rebuilds its model and
    calls `set_tree`.
  - Its own validity (S11.12): the target is live and is not a source, there is no sibling slot at the
    root, and no cycle.
- **omriss discards the event today:** `document_map_pane.rs`, `ItemTreeEvent::Drag(_) => {}`. A press on a
  row reaches omriss only as `Selected`.

## 3. What a drop means in a Markdown document

Let S be the dragged section (with its subtree), and T the row it is dropped on.

| Drop | S lands | S's new level |
|---|---|---|
| Before T | immediately before T's heading | T's level |
| After T | immediately after T's whole section (T's subtree included) | T's level |
| Into T | after T's whole section, as T's last child | T's level + 1 |

- **The whole subtree keeps its shape.** Every heading in S shifts by the same amount, as a level change
  shifts it today.
- **A drop where S already is** (before its next sibling, after its previous one, or into its parent as the
  last child when it is already last) is **no change**: nothing is written, and no undo step is made.
- **One section per drop.** If the tree hands over more than one source (a multiple selection), the drop
  is refused with words, not narrowed to one. The Map's selection is single today; the rule keeps it
  honest if that changes.
- **Markdown only in this RFC.** JSON rows offer no drop zones. JSON's keys and array elements are another
  design (an object's order is not meaning, and an array's is).

## 4. One change, made only if it reads as intended

- **One new core operation**, `move_section_to(id, target, position, revision)`, as a **pure text
  function** like `level_change_text` and `moved_text` (RFC-078 §8.3, §10). It cuts S's text, shifts its
  levels with the existing per-heading edit (the `#` run, or the setext underline within two levels), and
  inserts it with the existing `joining_separator`. It is not a sequence of existing operations: each step
  would be its own undo entry, and a middle state could be refused when the result is not.
- **The same postcondition**, extended to the whole intended outline:
  - the new outline is exactly the intended one: same nodes, titles, the intended order and levels, the
    same containers (RFC-078 §8.1);
  - every link reference label leads where it did (RFC-078 §9.1).

  Otherwise it is refused with `ReadsDifferently` and nothing is written.
- **The same refusals as today, with their words** (RFC-090 §13.5): level beyond 6 or below 1 ("This
  heading, or one under it, …"); a setext heading beyond two levels; a heading in, or a seam at, a list or
  quote (RFC-078 §7.4, §8.1); into its own subtree.
- **Undo** takes the whole drop back in one step, and redo makes it again.

## 5. Before the user lets go

- **The drop zone says whether a drop there will be made.** On entering a zone, the Map asks
  `move_section_to` as a dry run, once per (source, target, position, revision), and keeps the answer, as
  the open row menu does (RFC-078 §8.3).
  - A zone that would be made shows the usual insertion line, or the outline of the target for "inside".
  - A zone that would be refused shows that it is not a place to drop, and its reason is in the tooltip
    and in the live region, so it is said, not only drawn.
- **Release over a refused zone** changes nothing and says why in the status line.
- **Esc cancels** a drag (the widget's `Cancelled`), and so does a release over nothing.
- **A press that does not move is a click**, and opens the row as today (`ItemDragOutcome::Clicked`). The
  click and the drag are one event stream, so routing drags must not delay or swallow clicks; a test holds
  it.
- **Long maps:** dragging toward the top or bottom edge scrolls the Map. If the widget does not, omriss
  adds it; it is measured first and reported.

## 6. The editor view follows the drop (owner, 2026-12-09)

A drop is one more way into the row menu's path, not a second refresh mechanism:

1. **Commit pending typing, then find both S and T by where their headings are** (`commit_and_find`,
   RFC-090 §14.1). A commit can change both ids, so both are tracked across it. If either cannot be found,
   stop with the stale-section words and show the document as it is.
2. **Run `move_section_to`**, taking `Before` as the row menu does, for the late-typing machinery
   (RFC-090 §8.1, §15).
3. **The session is on the moved section afterwards.** The Map selects its row, the field shows its text
   (`sync_draft`), and focus returns to its row. The user dragged it, so it is the subject.
4. **Late keys** that arrive during the drop are placed where they were typed, or said (RFC-090 §15, §16).
5. **The status line says what happened**, in both locales: "Moved “{title}” before “{target}”." /
   "…after…" / "…into…". A refusal says why.

## 7. Nothing is mouse-only

The row menu's moves (up, down, in, out) stay the keyboard way and reach every position a drop reaches,
in steps. No new keyboard drag is added in this RFC: one keyboard model is enough, and RFC-081's study
(item 11) decides any new keys. The live region announces the drop's result, and a refused zone's reason,
so a screen reader user who uses a mouse hears what happened.

## 8. Validation

- **Level 1, core** (`move_section_to`):
  - every (S, T, position) over generated documents, ATX and setext, with containers and duplicate link
    definitions in the generator;
  - the result is the intended outline, or a refusal with the right reason;
  - the dry run and the operation always agree;
  - no-op drops write nothing;
  - one undo restores the exact bytes, CRLF and lone CR included.
- **Level 2, components:**
  - a drag over the mounted Map with the field mounted;
  - the drop after typing a new heading (both ids shift);
  - a click that is not a drag still opens the row;
  - Esc cancels;
  - a refused zone says why;
  - the field, the selection and focus end on the moved section.
- **Linux GUI** (`scripts/gui/`, xdotool): press, move and release on real rows. The file's bytes after
  save are the truth. A red run on a build that discards the drop.
- **Windows** (RFC-091 §3.2): the same with `SendInput` mouse events on `windows-latest`, read through the
  DevTools port. A red run on a build without the change.
- Mutations for each rule above, each caught.

## 9. Out of scope

- JSON drag and drop (§3).
- Several sections in one drop (§3).
- Dragging between documents or windows, or from the Map into the writing area.
- Dragging cards in the overview (possible later; the same operation would serve it).
- A keyboard drag mode (§7).

## 10. Acceptance criteria

1. A section is moved before, after or into another row by dragging, as §3 says, in one undo step.
2. Every drop that is made reads as intended (§4). Every drop that is refused says why, before release and
   after it (§5).
3. After a drop, the field, the Map's selection and focus are on the moved section. Pending and late typing
   is kept where it was typed (§6).
4. Clicks on rows behave as before. Esc cancels a drag.
5. Linux and Windows checks pass on the change and fail on a build without it (§8).
6. The keyboard reference and the user guide describe drag and drop, and the row menu as its keyboard
   equivalent. The CHANGELOG says so.

## 11. PR 1 accepted; PR 2 ordered (2026-12-29)

**Accepted:** `23add51` and `30aaf2d` (review 145).
`Document::move_section_to` and `move_section_to_dry_run` share one
planner, so the dry run and the operation cannot disagree.
- Every (S, T, position) of 1200 generated documents was checked against a
  model.
- 29 + 8 mutations were caught; the one equivalent mutant was removed as
  redundant.
- 551 core tests passed on LF and on CRLF checkouts.
- The structure-change guard lists the new mutator.

**The dev team's questions, decided:**
1. A no-change drop is `Ok(DropOutcome::NoChange)`. Nothing happened, and that
   is not an error. The dry run's `NoChange` lets the zone say so.
2. `DropPosition` belongs to core; PR 2 maps the widget's onto it.
3. A drop on the root is refused with `StaleTarget`. The UI cannot send it
   (D6), so its words are never shown.
4. No change is decided before the container refusals. Calling a non-move
   "refused" would mislead.
5. A drop that changes only the level is made, as §3's table says.

**What `dioxus-swdir-tree` 0.9.3 does differently (D1–D6), decided for PR 2.**
omriss handles each itself, so that 0.20.0 does not wait on another
crate's release:
- **D1.** With drag and drop on, a click is mouse-down then mouse-up on the
  pressed row, and the host selects. The Map selects with `Replace` only, so
  no selection mode is lost. A test holds that a click still opens the row,
  and that a press, a move and a release back on the same row is a click.
- **D2.** A release anywhere outside the tree cancels the drag. omriss listens
  at the window while a drag is on.
- **D3.** Esc cancels a drag wherever the keyboard is.
- **D4.** omriss scrolls the Map near its top and bottom edges while dragging.
  It is measured, as §5 asked.
- **D5.** A zone that omriss would refuse never looks like a drop. omriss marks
  it with its own class and `aria-disabled`, with the reason in the tooltip
  and the live region (§5). The dry run is asked at `Entered`, once per
  (source, target, position, revision).
- **D6.** Nothing to do.

The dev team writes up D2–D5 as notes for `dioxus-swdir-tree`'s team in
`.git-exclude/upstream/`. omriss keeps its own handling until a release of
that crate makes it unnecessary.

**PR 2** is the Map's drop: §5–§7, D1–D5, §8 Level 2, the Linux GUI check
and the Windows check (RFC-091 §3.2), each red on a build that discards
the drop.

## 12. PR 2 accepted; PR 2b ordered (2026-12-29)

**Accepted:** `c9d191e`, `7f905f9`, `6c51918`, `0344358`, `780f0f1`,
`1727612`, `e7174d9`, the `map-drop` row of `2472ac0`, and `6223a6d` (review
149).
- **Linux:** six cases with a real pointer, red on the build before.
- **Windows:** three cases with SendInput, red on the build before.
- **Level 2:** 17 tests. 17 of 19 mutations were caught; the other two are
  the two format guards, which cover each other, and both are kept.

**The dev team's deviations, decided:**
1. **omriss's own drag instead of the widget's (D1):** accepted. The Map draws
   its own rows, and its clicks and accessibility tree are unchanged when no
   drag is on.
2. **The reason is a visible caption and the live region, not a tooltip:**
   accepted, and §5 and §11 D5 are read so. A tooltip needs a pause that a
   drag does not have. No `title` is added.
3. **A no-change zone is dotted, and says nothing would change:** accepted.
4. **The titles in the caption and the status line must carry `lang=""`.**
   RFC-079 §9's one rule is that a sentence holding the user's text renders
   it as its own element (`SentenceText`). These are the first status-line
   sentences with a user's title, so the status line learns pieces. Ordered:
   PR 2b, with a test that the titles there are `lang=""` and the words
   around them are not.
5. The exemption for `drag_window.rs`'s one answer: accepted, as reasoned.
6. **CHANGELOG:** written by the architect (`[Unreleased]`, 2026-12-29).
7. Esc stopped during a drag: accepted, and documented.
8. The release outside the Map and the auto-scroll are checked on Linux
   only: accepted. The release's Windows run checks the drop, a refusal and
   Esc.

**Before the tag:** `windows-checks.yml`'s `mapdrop` step has not yet run
from `main`. A dry run of `main` runs it.

### 12.1 PR 2b accepted (2026-12-29)

**Accepted:** `7375a7d` (review 152).
- The status line carries pieces through `say_pieces`. The pieces are used
  only while the line still says that sentence, so a later message
  needs nobody to clear them.
- The drop's caption and status line render the titles as `lang=""`
  elements. The caption's flat `title` attribute is gone.
- **Level 2** reads the real markup: titles as their own elements, the
  words without `lang`, and a title with markup or braces kept whole.
- **Windows** `pagelang`: two `lang=""` titles under `<html lang=en|ja>`.
  This is red on the build before.
- 7 mutations caught.

**Item 2c, small:** the dev team found no other status line with a user's
name in it, but did not audit every sentence. That audit is ordered: list
every `t_args` call whose argument can be the user's text (a path, a
title, a file name), and move each to `t_pieces`/`SentenceText`. Add a
source test that fails on a new one.

### 12.2 Item 2c accepted; item 2d ordered (2026-12-29)

**Accepted:** `4cf858b` (review 154). The audit read:
- all 21 production calls of `t_args`;
- `format!`, `.replace`, and every non-literal `status.set`;
- every catalog placeholder.

No call holds the user's text. The user's placeholders are filled only
through `t_pieces` with `Arg::Theirs`. `sentence_rules.rs` keeps it so,
with four rules and five mutations.

**Its two questions, decided:**
1. **A language's own name keeps its own language: item 2d.** "Same as my
   computer (currently: 日本語)" and the language choices themselves (`span
   { native_name }`) show a language's name in that language. Inside an
   English interface, a screen reader speaks 日本語 in an English voice. The
   name is neither the user's text (`lang=""`) nor the interface's. A third
   kind of piece carries the name's own language (`lang="ja"`, `lang="en"`),
   and every place that shows a language's own name uses it. That includes
   the choices, which are not sentences. A test, and the Windows `pagelang`
   check, read it.
2. **The operating system's window title** has no `lang`, and the page
   cannot give it one. Recorded, and nothing is done.

### 12.3 Item 2d accepted (2026-12-29)

**Accepted:** `5913d2c` (review 155).
- `Arg::In` and `Piece::In` carry a language tag, and `SentenceText` draws
  them as `<span class="language-name" lang="…">`.
- The Settings choices and "Same as my computer (currently: …)" use them.
  The labels no longer carry a `lang` of their own.
- `sentence_rules.rs` rule 4 holds it, and the earlier rules now read calls
  that span lines.
- **Level 1 and Level 2** pass; 6 mutations are caught.
- **Windows** `pagelang`: passes in en and ja, and fails on the build before.

RFC-092 is built: the drop, its words, and every sentence's language. It
moves to `done/` when the tag ships it.

### 12.4 A defect found in RFC-080's PR 2: Esc does not cancel the next drag after a release outside (2026-12-30; review 165)

The dev team found this while building the Map panel, on today's build too
(2 of 3 runs; 3 of 3 on PR 2's), in a wide window as well:
- a drag is let go outside the tree, which cancels it as D2 says;
- the **next** drag's Esc does nothing;
- the release then **drops the section**.

That is a move the person tried to cancel, done to their document. Undo
restores it, but a cancel that does not cancel breaks the promise that
nothing happens to the document that the person did not ask for. After an
Esc-cancelled drag or a drop, the next Esc works (3 of 3 each).

The evidence is
`.git-exclude/review-request/080-pr2-map-panel/evidence/drag-esc-after-outside-release.{sh,txt}`.

**Ordered before anything else:**
- find the state the outside release leaves behind;
- fix it where the drag's state machine is, so that no ending of a drag can
  leave the next one unable to cancel;
- Level 1 for every ending (drop, Esc, outside release, button no longer
  held), each followed by a drag that Esc cancels;
- the GUI script red on today's build;
- a mutation.

This blocks the 0.20.0 tag.

#### 12.4.1 Fixed (2026-12-31; review 166)

**Accepted:** `1c393d7`.
- **The cause was in the page, not in the drag's state.** Level 1, for
  every one of the six ways a drag ends, shows the Rust state clean.
- In the first drag, the pointer moved from a row into the Writing Area and
  WebKitGTK's own mouse selection followed it (64 characters). The release
  outside cancelled the drag (D2), but the selection stood. While it stood,
  the engine took the **first** Esc `keydown` of the next drag for itself.
  The page logged no `keydown` at all, so Rust never heard the key.
  - Without the fix this happened 10 of 10 times.
  - Why the engine does this is not established. A selection the person
    makes does not do it, only one made by the drag.
- **The fix:** a press that starts in the Map does not start a selection
  (`selectstart` is prevented while that press is down). A press anywhere
  else is the page's, as before.
  - The flag is reset by every press, so it cannot stay set.
  - **The visible change is accepted:** a section dragged across the
    Writing Area no longer paints a selection over the text, which was
    never meant.
- **Proof:** `regress-map-drop.sh` case 7 (every ending followed by an Esc
  that cancels) is red on today's build and green now.

**Required before the tag (with RFC-080 PR 3):** mutation D3 (every press
forbids selection) is caught only by the source shape. Selecting text in the
Writing Area with the mouse is basic editing, and no GUI step reads it.
`regress-map-drop.sh` gains a step:
- after a Map drag, select a word in the Writing Area by dragging the
  mouse;
- read the selection (AT-SPI text selection, or the field's own
  `selectionStart`/`selectionEnd`);
- D3 must then be caught by the GUI.
