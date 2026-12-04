# RFC-087: Hide the Document Map

**Project:** omriss — Omriss Editor
**Milestone:** M16 — Readable and operable (0.19.0); **a 0.18.0 slice by the owner's decision of 2026-12-03 (§6)**
**Status.** Proposed — the §6 slice is built (`84353de`), decisions in §7–§8; PR 2 landed (`0e1d3e5`); PR 1–4 landed (the 0.18.0 slice complete, `54cedb6`); decisions in §9–§10. The rest (§6's list) is 0.19.0, **built inside RFC-081 and RFC-079, not as a separate item** (ROADMAP 0.19.0 scope): the shortcut and "Go to Document Map" by RFC-081, the layout check over the hidden state by RFC-079. This RFC moves to `done/` when both have landed.
**Document type:** Detailed RFC design
**Primary audience:** Architect, UI/UX designer, Rust developer, QA engineer
**Depends on:** RFC-049, RFC-059, RFC-079, RFC-083
**Related RFCs:** RFC-060, RFC-080, RFC-081

---

## 1. Summary

A writer can hide the Document Map to give the Writing Area the window, and
show it again with one visible button. Owner's idea, 2026-11-28: "enable the
author to focus on writing".

**Scope, owner's decision of the same day: the map only.** The toolbar and
the status bar stay. Save, Undo and the unsaved-changes notice stay where
they are, so hiding the map can never hide the state of the user's work.

## 2. Design

1. **One state: the map is shown or hidden.** It is shell view state, the
   same in every view and every format, and it is not part of the document.
   It is remembered between sessions through RFC-083's settings, which also
   land in 0.19.0. Shown is the default.
2. **One visible control, always in the same place.** A toolbar button that
   says what it will do: "Hide Document Map", or "Show Document Map" while it
   is hidden. It is a word, not an icon alone (RFC-080 §5.4 rule 2), and it
   is never hidden itself, so the way back is always on screen (rule 3). The
   button does not move when its label changes (rule 11).
3. **The same command elsewhere.** It is in Quick Actions, and the keyboard
   reference lists it. Its shortcut comes from RFC-081's key study, not
   chosen here. RFC-081's "Go to Document Map" shows a hidden map and then
   focuses its active node.
4. **Hidden means gone for everyone.** The map is removed from the page,
   not only made invisible, so a screen reader does not find a landmark that
   is not there. The button carries the state in its name. RFC-060's landmark
   test covers both states.
5. **Focus.** Hiding the map while focus is inside it moves focus to the
   Writing Area's primary control, through `focus.rs`'s existing fallback
   (RFC-059 §12). Showing the map does not take focus away from the writer.
6. **The text stays readable when it gains the width.** The Writing Area
   column gets a maximum width in `em` (RFC-079), so lines do not grow to
   the full window. The column is centred and its text is aligned to the
   start (RFC-080 §5.4 rule 4).
7. **Nothing else is lost.** The breadcrumb and Up, search, Subsections and
   Quick Actions all move through the document without the map.
8. **One mechanism for narrow windows later.** RFC-080 §5.6 (0.20.0) makes
   the map a panel below a width measured in `em`. It reuses this state and
   this button instead of adding a second way to show the map.

## 3. Non-goals

- **Hiding the toolbar or the status bar** (a "zen mode"). The owner kept
  them, because they show the state of the user's work.
- Resizing the map's width by dragging.
- Hiding per document.

## 4. Validation

- Level 2: the toggle hides and shows the map in every view; the button's
  label in both locales; focus moves out of a hidden map; RFC-060's landmark
  test in both states.
- RFC-079's layout check, with the map hidden: every view × text size ×
  locale. The Writing Area column respects its maximum width.
- Settings: the choice survives a restart (RFC-083).
- GUI: hide, write, search, open a section from the breadcrumb, and show the
  map again with the button, Quick Actions and the shortcut.

## 5. Acceptance criteria

1. One visible, labelled button hides and shows the map, and it is always
   on screen.
2. Save, Undo and the unsaved-changes notice are unaffected.
3. A hidden map is absent from the accessible tree.
4. Focus is never left on nothing when the map hides.
5. The choice is remembered.

## 6. The 0.18.0 slice (owner, 2026-12-03)

The owner wants the toggle **before** the 0.18.0 Windows checks, so that
they test it with the release. The release candidate is rebuilt after it,
and the owner's Windows checklist gains a step for it.

**In the slice:**
1. **§2.1, the state, remembered** through one new `AppSettings` field,
   `document_map_visible` (serde default `true`, so existing settings files
   load unchanged). RFC-083 later shows it with the other settings and
   presents it without changing what is stored.
2. **§2.2, the toolbar button**, in words: "Hide Document Map" / "Show
   Document Map" (「ドキュメントマップを隠す」 / 「ドキュメントマップを表示」).
   It sits immediately before Search, with the other view controls, and it
   does not move when its label changes.
3. **§2.3, the Quick Actions command** with the same words, and listed in the
   keyboard reference. **No shortcut in this slice:** keys are chosen by
   RFC-081's study, not here.
4. **§2.4, hidden means removed,** and RFC-060's landmark test covers both
   states.
5. **§2.5, focus:** leaving a hidden map goes through `focus.rs`'s fallback.
6. **§2.6, a maximum width** for the Writing Area column while the map is
   hidden, in `em`, centred, with text aligned to the start.
7. **§2.7,** nothing else is lost.

**Not in the slice, still 0.19.0:**
- the shortcut (RFC-081);
- "Go to Document Map" showing a hidden map (RFC-081);
- the narrow-window panel (RFC-080 §5.6);
- RFC-079's layout check over the hidden state.

## 7. Decisions on the slice (2026-12-03)

Accepted. The GUI run covered every step:
- hide and show by the button and by Quick Actions;
- write and save while hidden;
- search and the breadcrumb while hidden;
- restart, with the choice remembered.

Focus leaves a hidden map, and the screenshots read right. Nine mutations,
all caught.

The dev team's calls:
1. **56em, accepted.** It is the column a writer already has beside the map
   in the default window, so hiding the map never narrows the text. A
   narrower, WCAG 1.4.8 measure would make "more room" give less. Line length
   as a reader's choice is RFC-080's, in 0.19.0.
2. **The map stays mounted and renders nothing,** so opened branches
   survive. Accepted.
3. **Disabled on the Welcome screen,** as Search is. Accepted.
4. **Focus in views with no primary surface** goes to `div.app` (RFC-059
   §12.3). Accepted.
5. **The toolbar wraps** rather than pushing the view controls off the
   window. **Accepted, and necessary:** without it, at 640px the button that
   shows the map again left the window, against §2.2.

**PR 2: the one gap, option (a).** With the map hidden, plain file text for a
file whose structure cannot be shown loses the sentence saying why. That
sentence lived only in the map. While the map is hidden, the plain file text
view shows the map's sentence: the same function and the same catalog key,
not a copy. When the map is shown, it stays in the map only, so it is never
shown twice. That covers unreadable files, unsupported formats, plain text
and too many values, in both locales.

## 8. The owner's findings, and the side-nav pattern (2026-12-03)

PR 2 is accepted. While the map is hidden, plain file text shows the map's
"why" sentence, exactly once; nine level-2 cases and six mutations cover it.

**Finding 1, the toggle is not intuitive.** The owner expected the web
side-nav toggle. A text button at the right of the toolbar is far from the
panel it hides, so neither state's control sits where the map is.
**Owner's choice: the side-nav pattern, both controls at the edge.** It
replaces §2.2's toolbar button:

1. **Shown:** the map's own header has a button at its end, "« Hide"
   (「« 隠す」), whose accessible name is "Hide Document Map".
2. **Hidden:** a slim strip stays at the left edge where the map was, for the
   full height of the body. **The whole strip is one button**, a large
   target (RFC-080 §5.4 rule 7). It shows "»" over the word "Map"
   (「マップ」), and its accessible name is "Show Document Map". It is never
   hidden while the map is, and it is not a landmark: a button in the body,
   in front of the Writing Area in the tab order.
3. **No toolbar button.** It is removed. The toolbar's wrapping (§7.5) stays,
   because it helps narrow windows anyway.
4. **Neither control on the Welcome screen,** where there is no map.
5. **Focus.** Hiding moves focus to the Writing Area's primary control, as now.
   **Showing by the strip** puts focus on the map's selected row, or on the
   tree, because the user asked for the map. Showing through Quick Actions
   does not take focus (§2.5). The strip and the header button are each
   removed when their state ends, and focus never stays on a removed control.
6. Quick Actions, the remembered choice and §6.6's column are unchanged.

**Finding 2, map labels are not aligned.** A row with children has a caret
(▸/▾) before its icon. A row without children has a single space, which is
narrower, so siblings' labels start at different places. **Every row
reserves the caret's slot at the same fixed width.** A leaf's slot is empty,
is not clickable, and is hidden from assistive technology. This is older than
RFC-087, and it is fixed in PR 3.

## 9. Decisions on PR 3 (2026-12-04)

Accepted:
- the side-nav pattern as the owner chose it;
- aligned labels, confirmed in the screenshot (branch and leaf icons at one
  x);
- 16 mutations caught;
- the GUI run, including typing not yet applied surviving a hide and a show.

1. **Showing by the strip focuses the tree**, with the selected row
   highlighted and scrolled into view, rather than the row itself (rows take
   no focus of their own). Accepted. A roving `tabindex` is RFC-081's (§6.5).
2. **An empty or unreadable map has no tree**, so the strip leaves focus with
   the fallback. Accepted.
3. **`data-focus-claim`**, a new mark in RFC-059 §12's table: an element asks
   for focus when it is *added*. It sits on the pane, and only the strip sets
   it. Accepted. It keeps focus declarative, in `focus.rs`.
4. **PR 4, an older bug: Enter on a focused button in the overview also opens
   a card.** The application's Enter ("open the selected card") fires
   whatever has focus. Enter on Search opened Search *and* navigated. **Fix it
   once, at its cause:** the overview's Enter and arrow keys act only when
   focus is on the overview itself (a card, or the application root), never
   on a button, link, input or text area. The two guards PR 3 added for its
   own buttons then become unnecessary and are removed. A test presses Enter
   on every toolbar button and checks that no card opens.

Recorded, not changed: a wrapped two-line label centres its icon between the
lines. That is 0.19.0's layout work (RFC-079).

## 10. PR 4 accepted (2026-12-04)

The overview's Enter, Up and Down act only on its own focus: one wrapper,
with no guard per button. The GUI run shows that Enter on every toolbar
button and on both map controls does its own job and opens no card. The old
build fails at the first button.

- **Found and fixed before committing:** a `display: contents` wrapper made
  `WebKitWebProcess` abort when Search closed. It is now an ordinary flex
  column; the layout is byte-identical in five screenshots, and a test
  forbids `display: contents`. The cause inside WebKitGTK is unknown.
- **For 0.19.0:**
  - **RFC-081:** after Up or Down on a card, focus stays on the first card
    while the highlight moves; Space on a card does nothing.
  - **The GUI harness:** detect a new `WebKitWebProcess` core dump directly.
