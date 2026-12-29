# Structural Editing

omriss lets you reorganise your document's heading hierarchy without touching
the body text. Structure actions live in the **Document Map**, not in the
Writing Area. Use `+ Top` to create a new top-level section. Select a
section row to use the same creation strip for `+ Inside` and `+ After`, or
use its `...` actions to rename, move, join, or delete sections.

---

## Move Out and Move Inside

**Move out one level** raises the heading level by one step (for example H3
to H2), making the section a higher-level concept in the hierarchy. **Move
inside previous section** lowers it (H2 to H3). The selected section's
subtree moves with it, so child sections remain children of the moved section.

Buttons are disabled when the operation would be invalid:

- You cannot move an H1 heading farther out; it is already at the top level.
- You cannot move an H6 heading deeper.
- A heading underlined with `===` (level 1) or `---` (level 2) moves between
  those two levels by changing its underline; its title line is not touched.
  Such headings have only two levels, so a level-2 underlined heading cannot be
  moved in, nor a section that has one under it; the button says why.
  omriss does not turn an underlined heading into a `#` heading for you.
- An underlined heading inside a list or a quote is not changed.

When moving a non-last child out one level, omriss places the moved section
after the parent section's remaining children. This keeps following siblings
under their original parent instead of accidentally making them children of
the moved section.

---

## Move Up / Move Down

These swap the focused section with the adjacent sibling in source order,
keeping the full subtree (all children and descendants) intact. The buttons
are disabled when the section is already at the top or bottom of its siblings.

A move, in or out, up or down, is not made if it would change where a link
leads. This happens when the same link reference name is defined twice
(`[x]: ...`): the first definition wins, and moving text can put the second one
first. The button says that omriss would read part of your document
differently. Give the two definitions different names, then move the section.

---

## Drag and drop

A section can be moved by dragging its row in the Document Map. Press the
row, hold the button, and move over another row: the row is in three parts. The
top part is **before** that row, the middle is **inside** it (as its last
child), the bottom is **after** it. A line under the Map's rows, which is
also read out, says what a release there would do: "Drop here to move "B"
after "C"." The section goes with its whole subtree, and the move is one step
in Undo.

Where a move would not be made, the place is drawn with a dashed outline and
the line says why: a section cannot go inside itself or one of its own
subsections, and a move that would change where a link leads is refused as the
buttons refuse it. A place where the section already is is drawn dotted and
says that dropping there changes nothing. Releasing on such a place changes
nothing, and the status line says why.

After a drop the moved section is the one open in the Writing Area, selected in
the Map, and the keyboard is back where it was; typing that was waiting is
kept in the section it was typed in.

To cancel a drag, press **Esc**, or let go of the button outside the Document
Map. A press and a release on the same row is a click, as before. The Map
scrolls by itself while you hold the pointer near its top or bottom edge. JSON
documents have no sections to drag.

The "…" menu of a row does the same moves from the keyboard: Move up, Move
down, Move inside previous section, Move out one level.

---

## Merge Into Previous Section Content

**Merge into previous section content** removes the focused section's heading
marker and keeps its heading text and body text as part of the previous
sibling's content. The focused section is no longer a section after this
operation. When safe, its child sections become children of the previous
sibling.

This action is disabled when the previous sibling already has subsections. In
that shape, removing the focused heading could make the joined text belong to
the previous sibling's last child instead of the previous sibling itself.

This operation cannot be undone by merging again — use **Ctrl+Z**
(Undo) to restore the heading.

---

## Add section

The Document Map's `+ Top` button opens a dialog where you enter a title. It
always creates a new top-level section.

After you select a section row, `+ Inside` creates a child heading at the end
of the selected section at the next depth level. `+ After` creates a sibling
after the selected section and its child sections. You can then move or
redistribute body text by editing normally.

If the heading would not become a section there — the place is inside a code block,
a comment or an HTML block that has not been closed — nothing is added, and the
status bar says so. Close the block in the text (for a code block or a comment), or
end an HTML block with a blank line, then add the section.

---

## Rename

Rename changes only the selected section's heading text. The body text, child
sections, sibling order, and surrounding file text are preserved.

---

## Delete Section

Opens a confirmation dialog showing the section title and the number of child
sections that will also be removed. Click **Delete** to proceed or **Cancel**
to abort. The deletion is reversible with **Ctrl+Z** (Undo).

---

## Undo

All structural operations are recorded in the same undo history as body
edits. **Ctrl+Z** reverses the most recent committed operation; **Ctrl+Y**
re-applies it. Structural edits are byte-exact: undo restores the source
character-for-character.
