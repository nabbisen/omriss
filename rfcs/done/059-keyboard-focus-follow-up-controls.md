# RFC-059: Keyboard Focus Follow-Up Controls

**Project:** omriss — Omriss Editor
**Milestone:** M10 follow-up hardening (proposed)
**Status.** Implemented (0.18.0) — the 0.18.0 slice: §6.2 containment (with RFC048-QA-019), §6.2a, §6.2b and RFC-060 F-4, by the design in §12 (PR 1 `481092f`/`ab96585`, PR 2 `64fc36c`, PR 3 `0786c7d`); verified on Linux and by the owner on Windows (§12.4). **Not built here, and carried:** §6.1, §6.3 and §6.5 by RFC-081; §6.4 by RFC-080 (§11a).
**Document type:** Follow-up RFC design seed
**Primary audience:** Architect, Rust developer, UI/UX designer, QA engineer
**Depends on:** RFC-048, RFC-049, RFC-050, RFC-051
**Related RFCs:** RFC-014, RFC-022, RFC-028, RFC-044, RFC-058

---

## 1. Summary

This RFC records the unresolved keyboard and focus-control follow-ups found
during RFC-048 M10 keyboard-only QA.

The follow-up theme is:

- make primary work surfaces directly reachable by keyboard;
- make transient overlays and Quick Actions fully self-contained keyboard
  contexts;
- define the pending-draft undo/redo contract;
- clarify dirty-state indicators.

This RFC is a tracking/design seed, not implementation authorization.

## 2. Motivation

RFC-048 introduced the split Document Map and Writing Area workflow. Manual
keyboard-only QA showed that the workflow can be completed without pointer
input, but several parts are still inefficient, unclear, or partially broken.

The issues are not all the same kind:

- some are accessibility/focus containment defects;
- some are interaction-design questions;
- some are wording/state-model questions;
- one is a direct keyboard navigation affordance gap.

Keeping these items only in `.git-exclude/qa/` would make them easy to lose
after the M10 QA package is closed. This RFC promotes the deferred items into
source-controlled design tracking.

## 3. Source Issues

This RFC tracks the following M10 QA findings:

- `RFC048-QA-010`: header and toolbar controls are reachable only after many
  Tab presses, which is technically keyboard-accessible but poor UX.
- `RFC048-QA-019`: Quick Actions is partially keyboard-fixed, but Shift+Tab can
  still escape or fail to cycle inside the palette.
- `RFC048-QA-020`: Ctrl+Z/Ctrl+Y behavior with a pending Writing Area draft is
  unclear and sometimes requires extra key presses before visible undo occurs.
- `RFC048-QA-021`: local draft dirty state and document unsaved state are both
  visible, but their different meanings are not obvious.
- `RFC048-QA-022`: keyboard users need direct focus shortcuts or commands for
  the Writing Area editor and the current active Document Map node.

The `+ Top` creation-strip question from `RFC048-QA-013` is intentionally not
tracked here. It is already tracked by
[RFC-058](./058-document-map-placement-complete-creation-controls.md).

`RFC048-QA-005` is also not tracked here because it is a manual retest gate for
the merge implementation, not a new design follow-up.

## 4. Goals

- Define a predictable keyboard path to the primary header/toolbar actions.
- Keep Quick Actions focus inside the palette until it is dismissed or a
  command is executed.
- Define whether pending-draft undo/redo belongs to the textarea's native undo
  stack, the app document undo stack, or an explicit staged model.
- Clarify dirty indicators so users can distinguish "draft not applied" from
  "document not saved".
- Add explicit keyboard commands or shortcuts for:
  - focusing the Writing Area editor;
  - focusing the active Document Map node.

## 5. Non-goals

- This RFC does not change Document Map creation placement; RFC-058 owns that.
- This RFC does not require drag-and-drop.
- This RFC does not change source-preserving edit semantics.
- This RFC does not replace the existing command registry model.
- This RFC does not require implementation before M10 release unless the owner
  classifies one of the tracked issues as release-blocking.

## 6. Design Questions

### 6.1 Header and Toolbar Reachability

The current problem is not that header controls are unreachable. The problem is
that reaching them through repeated Tab presses is slow and hard to predict.

Design options:

1. Add a command or shortcut that focuses the header action group.
2. Reorder the tab sequence so the header action group is encountered earlier.
3. Treat the header as command-palette-first and ensure every header action is
   discoverable and executable from Quick Actions.
4. Accept current behavior as a documented residual.

The review should decide whether this is a release-blocking issue or a tracked
post-M10 keyboard polish item.

### 6.2 Quick Actions Focus Containment

Quick Actions should behave as a keyboard-owned overlay:

- opening Quick Actions moves focus into the palette;
- ArrowUp, ArrowDown, Home, and End move the active result;
- Enter executes the active result;
- Tab and Shift+Tab remain inside the palette;
- Escape closes the palette and restores focus predictably.

The unresolved point from QA is Shift+Tab containment after partial fixes.
Implementation should not add more ad hoc traps until the intended focus owner
and restoration target are explicit.

**Measured, 2026-10-24** (RFC-060's first run, finding F-4). "Restores focus
predictably" is currently "restores focus nowhere": after Escape from Quick
Actions, and after Cancel from the confirm-delete dialog, **no node in the
accessible tree reports `focused`** at all. A single Tab recovers it, so a
sighted keyboard user sees a missing focus ring and presses Tab; a
screen-reader user is told nothing about where they are, because there is
nothing to tell.

This is evidence for the restoration target this section says must be made
explicit — and it widens the scope from the palette to **every** modal overlay.
`docs/src/known-limitations.md` covers shortcuts stopping after a view change;
it does not cover focus simply vanishing, which is a different symptom with the
same smell.

### 6.2a Saving costs the keyboard — first Windows observation, 2026-11-03

Observed by the owner during 0.17.0's Windows reduced run, at check C→D:

> Ctrl+S worked to save and the message was shown. However, next shortcut keys
> did not at all. I clicked the view with mouse. Then shortcut keys worked.

Two things make this more than a restatement of the known limitation.

**The trigger is a save as well as a view change** — corrected 2026-11-03,
after the owner reported that Esc out of a card produced the same state. The
save case is the one that is new; the Esc case is what the page already
describes. `docs/src/known-limitations.md`
titles the page "Keyboard Shortcuts Stop Working **After a View Change**" and
explains it through zooming. Ctrl+S changes no view. It does re-render — the
status becomes "Saved" and the dirty markers clear — and that is apparently
enough to replace the focused element, after which `div.app`'s `onkeydown`
(`shell/app.rs:235-236` as of 0.18.0 development) never sees another key.

A user reading that page would not expect **saving** to cost them the keyboard,
and saving is the most common action in an editor. The documentation is not
wrong so much as pointed at the wrong example.

**Windows and Linux differ.** Task 015's check D, on Linux, found that Esc
*did* work immediately after Ctrl+S. On Windows nothing did. Same code, two
WebViews — WebKitGTK and WebView2 place focus differently after a re-render,
and only one of them keeps it inside the handler's subtree. Whatever §6.1 and
§6.2 decide about focus ownership must therefore be verified on both, because
the platform that ships through the Microsoft Store is the one that fails.

**Resolved: Tab recovers.** Confirmed by the owner on Windows, 2026-11-03.
`RELEASE_CHECKLIST.md`'s release-blocking clause — "keyboard navigation traps
the user (no Esc/Tab escape)" — therefore does **not** fire: there is a
keyboard-only way out, and it is the one the limitations page already
documents. **Not release-blocking for 0.17.0; Major, and this section owns the
fix.**

What the fix must achieve is unchanged by that: a user should not have to
discover Tab after pressing Ctrl+S. §6.1 and §6.2's focus owner has to survive
a re-render, and must be verified on **both** WebViews (§6.2a's platform
note).

### 6.2b Ctrl+F opens a panel whose field is never focused — Windows run, 2026-11-03

Also from check D:

> Ctrl+F showed the search pane. However, it was not focused. Tab did not
> recover because Tab brought focus on "Open" menu.

Task 015 saw the same on Linux, where focus sat on "Show plain file text"
instead. The cause is now exact, and it is not the §6.2a mechanism.

`search_panel.rs:50` sets `autofocus: true` on the search field. **Task 019
established that the WebView does not honour `autofocus` on its own** — that is
why `modal_focus.rs` had to look the attribute up explicitly and call `focus()`
on it. The project therefore has three focus mechanisms and only two of them
exist:

| Overlay | Root class | Programmatic focus |
|---|---|---|
| Dialogs | `.modal-overlay[aria-modal="true"]` | `focus_active_modal()`, `app.rs:188` |
| Quick Actions | `.palette-overlay` | `focus_active_palette()` |
| **Search** | `.search-overlay` | **none** |

So the search field's `autofocus` is decorative, and has been since the panel
was written.

**Why Tab does not help here, specifically.** Tab from `<body>` goes to the
first focusable element in document order, which is the toolbar's Open button.
The search field is far later in the DOM, so the recovery that works everywhere
else merely puts the user at the start of the toolbar. §6.2a's "Tab recovers"
is true of the window, not of this panel.

**The fix already exists twice in the tree.** Giving `.search-overlay` the
treatment `.modal-overlay` and `.palette-overlay` already have is the shape;
what needs deciding in this RFC is whether a third copy is right or whether the
three should become one mechanism keyed on the overlay, which is the kind of
question §7 exists to answer.

**Not release-blocking for 0.17.0.** The limitation and its workaround are
documented, and nothing traps the user. It is held to 0.18.0 by the scope
freeze for the reason the freeze was written: the Windows run is finished, and
a code change now would require running it again.

### 6.3 Pending-Draft Undo and Redo

The Writing Area has two potential undo contexts:

- native textarea undo for the in-progress draft;
- app-level undo/redo for committed document edits.

The user-facing contract must be explicit. Candidate contracts:

1. While the textarea owns focus and has a pending draft, Ctrl+Z/Ctrl+Y operate
   only on native textarea undo/redo.
2. App-level undo/redo is disabled while a pending draft exists, and the app
   shows a status hint telling the user to apply or cancel the draft first.
3. Ctrl+Z first undoes within the pending draft, then crosses into app-level
   undo only after the draft is applied or empty.

The accepted contract must define visible status behavior and must not discard
unapplied text.

### 6.4 Dirty-State Indicators

Current behavior exposes two states:

- local draft dirty: the focused section draft differs from the current section
  snapshot and has not yet been applied to the in-memory document;
- document dirty: the in-memory document differs from the file on disk.

The design should decide whether the UI needs clearer labels, separate icons,
or documentation-only clarification.

**From the AT side, 2026-10-24** (RFC-060's first run, finding F-6): the
toolbar's dirty indicator carries the accessible name **"Unsaved changes"**,
and it was still in the tree beside a status reading "Saved" after a successful
save. Visually this is the stuck red dot recorded by Task 011 and Task 015 and
owned by RFC-069 §2.1. Spoken, it is not a stale pixel but a **contradiction in
words** — the application says "Saved" and "Unsaved changes" about the same
document at the same moment. Whatever §6.4 decides about labels and icons, the
indicator's accessible name must not be able to disagree with the status.

### 6.5 Direct Focus Commands

Keyboard-only users need direct movement between the two primary work surfaces.

At minimum, the design should define commands for:

- focus the Writing Area editor for the active section;
- focus the active Document Map node, not only the Document Map container.

The commands should be available from Quick Actions. Shortcut assignment should
avoid conflicts with platform and browser/WebView defaults.

## 7. Required Design Output

Before implementation, the design review should settle:

- whether each tracked issue is M10-blocking or post-M10 follow-up;
- the accepted Quick Actions focus containment model;
- the pending-draft undo/redo ownership contract;
- the dirty-state language or visual model;
- command identifiers and shortcut policy for direct focus movement;
- manual QA additions for keyboard-only and screen-reader passes.

## 8. Implementation Constraints

- Focus trapping must be centralized where possible, not duplicated across
  individual overlays.
- Keyboard event handlers must avoid reentrant signal borrow failures.
- Command registry additions must remain discoverable from Quick Actions and
  documentation.
- Any shortcut must be documented in the keyboard reference.
- Pending-draft handling must preserve user text even when navigation or undo
  is refused.

## 9. Manual QA Requirements

Manual QA must cover:

- opening Quick Actions, using Arrow keys, Enter, Tab, Shift+Tab, and Escape;
- focus restoration after Quick Actions closes;
- direct keyboard focus to the Writing Area editor;
- direct keyboard focus to the active Document Map node;
- header/toolbar action access without excessive Tab traversal;
- pending-draft Ctrl+Z/Ctrl+Y behavior before and after blur/apply;
- dirty-state indicators before draft apply, after draft apply, and after save;
- screen-reader naming for new commands and status messages.

## 10. Acceptance Criteria

- Every source QA issue listed in this RFC has a settled release classification.
- Quick Actions has a reviewed focus containment contract.
- Pending-draft undo/redo has a reviewed user-facing contract.
- Dirty-state indicators distinguish draft and document dirty states, either in
  UI or documentation.
- Direct focus commands are defined for the Writing Area editor and active
  Document Map node.
- Follow-up implementation includes regression coverage or manual QA evidence
  for keyboard-only workflows.

## 11. Open Questions

1. Should `RFC048-QA-019` remain blocking for M10, or can it be deferred with a
   clear release note?
2. Should direct focus commands use visible shortcuts immediately, or launch as
   command-palette-only commands first?
3. Should local draft dirty state remain a small section-level marker, or move
   into the global status/footer language?
4. Should header reachability be solved through direct focus, command coverage,
   or tab-order redesign?

## 11a. Where the open sections go (2026-11-26)

§6.1 (header reachability), §6.3 (pending-draft undo) and §6.5 (direct focus
commands) are carried by **RFC-081** (§3.4, §3.6); §6.4 (dirty indicators) by
**RFC-080** §5.4 rule 1. When this RFC's 0.18.0 slice is complete it moves to
`done/` with those sections recorded as carried, not as built.

## 12. Accepted Design for 0.18.0 (architect, 2026-11-14)

Scope: §6.2 containment, §6.2a, §6.2b and RFC-060 F-4. §6.1, §6.3, §6.4 and
§6.5 remain open.

Decided by the architect on the dev team's measurements
(`../handoffs/059-keyboard-focus-follow-up-controls/design-output.md`,
WebKitGTK 2.54.2). The measurements that decide it:

- On WebKitGTK, Ctrl+S keeps the same focused element. Focus is lost by
  **removal**: closing Quick Actions or a dialog, or entering plain file text,
  leaves `document.activeElement` on `<body>` — every time, not sometimes.
- That removal fires **no** `blur` or `focusout`. A `MutationObserver` sees it.
- Nothing is focused at launch either, so the first shortcut after start-up is
  lost too.

### 12.1 The principle

**Rust declares, one script acts.** Components say in markup what focus
should do; one script, installed once from `crates/components/src/focus.rs`,
does it. No component calls `document::eval` to move focus, and no
per-overlay or per-transition focus code exists.

| Markup | Meaning |
|---|---|
| `data-focus-scope="contain"` | a dialog, Quick Actions, a menu, the search panel, the settings popover: takes initial focus, keeps Tab and Shift+Tab inside |
| `data-focus-scope="panel"` | the preview: takes initial focus, does **not** contain Tab |
| `data-focus-arrows` | on a scope: arrow keys, Home and End move between its controls (dialogs and menus today; not Quick Actions, whose arrows move the active result) |
| `autofocus` | the control a scope focuses first; otherwise its first focusable control |
| `data-focus-return="ID"` | on a control that opens a scope: focus returns to element `ID`, not to the control (a row-menu item returns to its row's "Section actions" button, since the menu closes when its dialog opens) |
| `data-focus-primary` | at most one per view: the view's primary surface |

### 12.2 The script

One `MutationObserver` on the application root, one capture-phase `keydown`
listener on the document.

1. **A scope is added:** remember the element that had focus (or its
   `data-focus-return` target), then focus the scope's first control. "Had
   focus" is the last element a `focusin` reached, not `activeElement` at that
   moment: a menu item that opened a dialog is already removed by then, and
   removal fires no event.
2. **Focus is left on `<body>`** — checked one `requestAnimationFrame` after a
   batch of mutations, and only when `document.hasFocus()`, so another window's
   focus is never taken: focus the first of
   (a) the return target of the scope that just closed, if it is still in the
   document;
   (b) the current `data-focus-primary` element;
   (c) `div.app`.
   This one rule covers closing every overlay, a view change that removes the
   focused element, and launch. Restoration has no second code path.
3. **Tab or Shift+Tab inside a `contain` scope**, and arrows inside a
   `data-focus-arrows` scope: move focus within the topmost scope and call
   `preventDefault()`. This is synchronous inside the page, so it needs neither
   Rust nor a second copy of the keymap.
   - **Editable fields keep their keys.** Arrows, Home and End are not taken
     from a text `input`, a `textarea` or an editable element: they move the
     caret. Tab still moves between controls.
   - **IME composition is never interrupted.** A key with `isComposing` set
     is left alone, Tab included.
4. **Typing returns to the field.** In a `contain` scope whose `autofocus`
   control is a text field, a printable key pressed while focus is on another,
   non-editable control (a command in Quick Actions, a dialog button) first
   moves focus to that field, without `preventDefault()`, so the character
   lands there. This keeps Quick Actions' type-to-filter, which the scattered
   scripts used to provide. Space on a button is its activation, not text, and
   is left alone.

*Amended 2026-11-14, on PR 1's review: editable fields, IME and step 4 were
not stated in the first version of this section.*

**Found during PR 2, not in this slice: focus when a view opens.** §12.2
acts only when focus is left on `<body>`. Zooming into a section from the
outline therefore leaves focus on `div.app`, not in the new editor; and a JSON
node with no text control (the on/off pair, a `null` value, a closed group)
has no primary surface. Neither is a regression, and both are the question
§6.5 owns: where focus goes on a deliberate move between surfaces.

**Found during PR 1, not in this slice: keys handled twice.** The Document Map
tree's `onkeydown` (`document_map_pane.rs`) handles arrows, Home, End, Enter,
Escape and Space and calls only `prevent_default()`, so the same key also
reaches `div.app`'s shortcuts — Escape also zooms out, Enter and the arrows
also run outline commands. The section-title dialog had the same shape and was
fixed in PR 1. Whether any of the tree's double handling is relied on is not
yet known; it is decided with §6.5, which owns keyboard movement in the map.

Shortcuts stay in Rust on `div.app`. Catching keys at the document level
instead is rejected: deciding `preventDefault()` for a shortcut would need the
keymap duplicated in JavaScript (handoff §3, confirmed by the measurements).

### 12.3 Primary surfaces

| View | `data-focus-primary` |
|---|---|
| Markdown section focused | the section `textarea` |
| structured (JSON) node focused | its editor control |
| plain file text, editing | the raw editor |
| plain file text, read-only | the `<pre>`, made `tabindex="0"` with a translated accessible name, so a keyboard user can scroll it |
| outline, welcome | none — `div.app` |

Choosing a search result keeps focus in the search panel (§12.3a); closing the
panel restores it.

Document Map rows are not focusable today, so outline mode falls back to
`div.app`. Making them focusable is §6.5; the table gains a row when it lands.

### 12.3a Which scope (amended 2026-11-26, on the owner's check)

**Anything drawn over other content is `contain`; `panel` is only for
something that takes its own place in the layout.** The rule is geometric, so
it can be read from the stylesheet: `position: fixed` or `absolute` over the
page means `contain`.

The first version made the search panel `panel`, on the reasoning that it is
a landmark beside the document. It is not beside it: `.search-overlay` is
`position: fixed` over the right 380 px of the window, toolbar included. Tab
out of it therefore reached controls hidden underneath — the owner found it
on Windows, 2026-11-26, together with the same leak from the settings
popover. Both become `contain`. The preview stays `panel`: it is in the flow
(`.preview-pane { flex: 1 }`) and replaces the editor rather than covering it.

Consequences:

- **Focus lost inside an open `contain` scope** (an element in it removed by
  a re-render) goes to that scope's first control. Until now step 2 did
  nothing while a `contain` scope was open, which left focus on `<body>`.
- Choosing a search result **closes the panel** — the behaviour the panel
  already had — and §12.2 step 2 restores focus to the editor of the section
  now shown. (Corrected 2026-11-26 on PR 3's review: the first version of this
  line said the panel stays open, which no code ever did.) **The one explicit call (`focus_primary`)
  is removed** — nothing needs it any more.
- The settings popover's `role="menu"` is wrong — it holds a label and a
  `select`, not menu items — and so is the gear button's
  `aria-haspopup="menu"`. Both are removed: it is a disclosure (button with
  `aria-expanded`) whose content is a contained scope.

### 12.4 Windows

WebView2 is measured by the owner, with the checklist in `design-output.md`
§5. If it shows that the web view itself loses the keyboard — not just that
focus sits on `<body>` — then a page-side script cannot fix it, and a
host-side focus call is a design change that comes back to the architect. It
is not built speculatively.

**Result — owner, Windows, 2026-11-26, build of `6fce8e9` (PR 2): W1, W2 and
W3 pass.** After Ctrl+S the typed character landed in the text and Tab moved
on from the editor (to Preview), so focus never left it; Quick Actions then
Esc, and Ctrl+\` there and back, left the keyboard working; a fast Ctrl+S,
Ctrl+F opened search. §6.2a's Windows symptom does not reproduce with §12 in
place. **No host-side change and no PR 4.**

Noted, not a defect of §12: returning from plain file text puts the caret at
the end of the section text, not where it was. That is RFC-080 §5.4 rule 9's
"keep the user's place", which now covers view changes as well as display
settings. Also from W1, tracked separately: Ctrl+S at the end of a section's
text added a line break (Task 027).

## 13. Amendment, 0.18.0 section E (2026-12-04)

§12.2 step 2 restored focus when the focused element was **removed**. **A
focused control that becomes disabled now counts the same.** The toolbar's
Undo greys itself out when the last step is taken. In Chromium, as WebView2
uses, the next key then went to `<body>`, outside every handler, so the
shortcuts went quiet after such a click. Back and Forward behave the same,
and 0.17.0 had it too. Found by the dev team in a Chromium model; WebKitGTK
does not show it. The owner's Windows check F5 is the real test.
