# RFC-079: Presentation Foundation — Language, Direction, Scalable CSS, Layout Check

**Project:** omriss — Omriss Editor
**Milestone:** M16 — Readable and operable (0.19.0)
**Status.** Proposed
**Document type:** Detailed RFC design
**Primary audience:** Architect, Rust developer, UI/UX designer, QA engineer
**Depends on:** RFC-075
**Related RFCs:** RFC-030, RFC-043, RFC-060, RFC-073, RFC-080, RFC-081, RFC-082, RFC-083

---

## 1. Summary

The groundwork that RFC-080 (readability), RFC-082 (right-to-left readiness)
and RFC-083 (settings) all stand on, done once:

1. the page declares its **language and direction**;
2. **one pass over `style.css`**: sizes that scale, sides that follow
   direction;
3. a **layout check** — the GUI test rules' level 2 — so "nothing overflows
   at any size, language, palette, window size or direction" is a test
   result, not a screenshot.

Planned in `.git-exclude/specs/omriss-plan-accessibility-keyboard-rtl-draft.md`
and approved by the owner on 2026-11-26.

## 2. Findings (2026-11-26)

| Finding | Where |
|---|---|
| **No `lang` attribute anywhere.** A screen reader reads the Japanese UI with an English voice, or the reverse | no `lang` in `crates/` |
| No `dir` attribute; `Locale` has no direction | `crates/ui/src/i18n.rs` |
| 66 `font-size` declarations in `px` against 4 in `rem`/`em`; 393 `px` values in all. A root size change would scale almost nothing | `crates/app/assets/style.css` (1031 lines) |
| 28 physical `left`/`right` declarations, 0 logical; Document Map indentation is an inline `padding-left` | `style.css`, `crates/components/src/document_map_pane.rs:296` |
| Layout is verified only by real-window captures (level 3): no automated check of overflow, clipping or target size exists | `scripts/gui/` |

## 3. Design

### 3.1 Language and direction on the root

The root element carries `lang` (BCP 47 tag of the active locale) and `dir`
(`ltr` or `rtl`, from `Locale::direction()`, added here and returning `ltr`
for both existing locales). Both change when the locale changes. Nothing else
in the tree sets `dir` except RFC-082's per-text `dir="auto"`.

### 3.2 One CSS pass

- **Type, spacing and control sizes in `rem`**, so the root font size alone
  scales the app (RFC-080's text size). Borders and hairlines stay in `px`.
- **Physical sides to logical ones:** `margin-left` → `margin-inline-start`,
  `left:` → `inset-inline-start:`, `text-align: left` → `start`, and the
  inline indentation to `padding-inline-start`.
- **Colours stay tokens** (RFC-030's guard already enforces it).
- **At the default size the result is identical to today.** Proven by the
  layout check (§3.3) comparing every measured box before and after — not by
  eye.

`style.css` may be split into files by area in the same pass if that makes
the result clearer; one file or several is the implementer's call, recorded in
the PR.

### 3.3 The layout check

**What it proves**, for every view × text size (RFC-080) × locale × palette ×
window size × direction (RFC-082's pseudo-RTL):

- no element overflows its container or the viewport horizontally;
- no text is clipped without the full text being available;
- every interactive target meets RFC-080's minimum size;
- WCAG 1.4.12's text-spacing values break nothing.

**Proposed mechanism:** each view rendered by Dioxus's server-side renderer
(the components crate is renderer-portable, RFC-075), loaded with
`style.css` into **headless Chromium**, measured by an inline script that
writes its result into the page, read back with `--dump-dom`. Chromium is the
engine of WebView2, the Windows WebView; WebKitGTK differences remain a
level-3 spot check.

**Decided first by a spike, bounded by questions, not time.** It answers:

1. Does the server-side render of each view match the desktop's structure?
2. Can the measurement run with nothing but Chromium and the renderer as a
   dev-dependency?
3. Does a deliberately introduced overflow fail it?

It **stops and reports** the moment it needs a browser driver, Node, or any
new runtime dependency. The owner then decides, and the fallback is a
smaller matrix run at level 3 through `scripts/gui/`.

## 4. Non-goals

- No visual change at the default size.
- No new setting — RFC-083 owns settings.
- No RTL locale — RFC-082.

## 5. Validation

- `lang` and `dir` present and correct for each locale, and updated on switch
  — level 2 test.
- The layout check's before/after comparison at the default size: no box
  moved.
- A source test: no `font-size` in `px` and no physical `left`/`right`
  property in `style.css` (allow-list for hairlines, stated with reasons).
- The spike's three answers, recorded in this RFC.

## 6. Acceptance criteria

- A screen reader reads each locale's UI in its own voice (checked once with
  Orca, and on Windows by the owner).
- `style.css` scales from one root size and has no physical sides.
- The layout check runs in CI, or the spike's report and the owner's decision
  on the fallback are recorded here.

## 7. The spike answered; decisions (2026-12-09)

The spike's report is `.git-exclude/review-request/079-spike/README.md`; its prototype is in `evidence/`,
and nothing of it was committed. **The proposed mechanism works**, with no browser driver, no Node and no
runtime dependency. §3.3's three questions:
1. **The server-side render matches the desktop's structure** for the 7 views compared, element for
   element.
2. **Only Chromium and a dev-dependency are needed:** `dioxus-ssr` 0.7.9, which adds `askama_escape`.
   44 pages run in about 9 s.
3. **A deliberate overflow fails it**, 3 of 3.

What the real check must do, as the spike found:
- render the real `App`, in the `omriss` crate, through a `cfg(test)` hook that reaches each view by
  real commands through `dispatch`;
- give the text areas their text (the renderer writes `initial_value` as an attribute, which an engine
  ignores);
- ask for 87 px more height than the viewport;
- compare old and new CSS **in one run**, never against stored numbers, because fonts differ between
  machines.

**Decisions:**

1. **The root becomes 100 %, and the body is set to `0.875rem`** (option b). Today's root is 14 px, so
   `1rem` is 14 px, which nobody reading the CSS expects. With a 16 px root, every px value of today is
   an exact binary fraction of a rem (14 px = 0.875rem, 13 px = 0.8125rem), so **the comparison's
   tolerance is 0**. If a measured rounding needs one, it is at most 0.05 px, and it is stated with the
   value that needed it.
2. **Two modes of one check:**
   - **Assert** (the CI gate on every change): no horizontal overflow; no clipped text without the full
     text available; WCAG 1.4.12's spacing breaks nothing. There is an allow-list with reasons; its first
     entry is the plain file text at 640 px, which scrolls by design.
   - **Compare** (for any change to the CSS): every measured box before and after, the before CSS taken
     from the merge base, in the same run.
3. **Target size is recorded, not asserted, until RFC-080 sets its minimum and meets it.** The spike
   found targets under 24 × 24 px on 40 of 44 pages; that is RFC-080's data. The check then asserts
   RFC-080's figure.
4. **The views the check must cover** beyond the spike: JSON views, the unreadable pane, an open row menu,
   the title and open-error dialogs, the settings menu, the notice banner, and the hidden Map. Dialogs,
   the notice and the hidden Map are compared with the desktop's structure, as the 7 views were.
5. **CI runs it on `ubuntu-latest`** with the runner's own Chromium or Chrome, headless, with background
   networking off. On `windows-latest`, the Windows checks run **the same measurement script** in the real
   WebView2, through the DevTools port, on the views they already open. Chromium and WebView2 share an
   engine, but this is the one place to see whether they agree.
6. **§3.1's "root element" is `<html>`.** `lang` and `dir` are set on `document.documentElement` and
   change when the locale changes.
7. **§6's Windows screen-reader check is not the owner's** (owner, 2026-12-05: nothing is given to the
   owner to run). The Windows checks read `lang` and `dir` from the real WebView2's page. Orca on Linux is
   the dev team's level-3 spot check. Whether Narrator speaks Japanese in its Japanese voice is left to
   RFC-061's participants, and recorded as unchecked by machine.
8. §2's counts are old (`style.css` is 1197 lines today). The source test is the count that matters.

Handoff: `rfcs/handoffs/079-presentation-foundation/`.

## 8. PR 1–3 accepted; PR 4 (2026-12-19)

**Accepted:**
- **PR 1** (`f58dd71`, `f3d44c6`): `lang` and `dir` on `<html>`. Red proof on Windows: `lang=null dir=null`
  on the build before. Orca now speaks the interface in each language's voice. The GUI harness fails a run
  in which a process dumped core.
- **PR 2** (`faf86b2` … `5465c03`): the layout check runs in CI (`layout`) and in the real WebView2.
  - It found and fixed four faults:
    - a JSON value that widened the editor;
    - the same under 1.4.12;
    - a card and the folder path cut off with no way to read them.
  - Cut text is excused only by a title or label holding that text.
- **PR 3** (`60fe901`): the CSS pass. 9760 boxes, 0 differ, tolerance 0. 0 differing pixels in WebKitGTK.
  The same computed sizes in WebView2 at 100 % and 150 %.

**Residual, recorded:** CI's Chrome is not pinned, so an update of it can change a measurement. Assert
mode then fails on a real overflow in an engine like WebView2's, which is a signal, not noise.

**PR 4 (small, before the tag):**

1. **The user's own text carries `lang=""`** (language unknown), not the interface's language. omriss does
   not guess a document's language.
   - It goes on the writing fields, the Preview, the plain file text, and the user's titles in the Map,
     breadcrumb, cards and search results.
   - Today a Japanese document in the English interface is announced in the English voice, and shared
     Han characters may take other glyph forms.
   - A source test names every element that shows the user's text. The Windows `pagelang` check reads
     `lang=""` on them in WebView2.
2. **Every length in `style.css` is in `rem`**, except borders, radii, outlines, shadows and hairlines.
   These are named in the source test's allow-list with reasons (§3.2: "type, spacing and control sizes").
3. **Compare mode renders each side with its own markup and its own sheet** (each at its own commit), as
   PR 3's proof had to by hand. A sheet's meaning depends on its markup.

## 9. PR 4 accepted; round before the tag (2026-12-20)

**Accepted:** `7e89506`, `ed6ed2a`. The user's text says `lang=""`, every length is in `rem` or named, and compare
mode renders each side with its own markup. Answers to the report's questions:
- **`em` counts as relative**: it follows the reader's size.
- **The two 1 px hairlines** stay.
- **The taller Japanese value field** is the accepted cost of not guessing a language.

**Before the tag:**
1. **The interface's own words must not inherit `lang=""`.** Today the placeholder and `aria-label` of the
   writing fields, the plain file text editor, the JSON fields, the search field and the split dialog's
   title field are announced as "language unknown". That moves §8.1's fault onto the interface.
   - A field with `lang=""` is named by `aria-labelledby`, pointing at an element in the interface's
     language. A hint is `aria-describedby`, the same way.
   - It carries no `placeholder` and no `aria-label`.
   - A test checks every view: no element with `lang=""` (or under one) has an interface string in an
     attribute. `title` is allowed only when it holds the user's own text.
2. **One rule for a sentence that holds the user's text**: the user's part is its own element with
   `lang=""`.
   - It covers the open-failure message, so that exception goes.
   - It covers the settings notices that name the file.
   - Those notices get a layout view, so the scan sees them.
3. **The source guard is held tight:**
   - the value must be exactly `""`;
   - the attribute must be on the element itself (no "within three lines");
   - every element with the class is checked, not the first.
   - `ABSOLUTE_ALLOWED` names its two selectors, not any `width: 1px`;
   - the `style:` scan reads a style written over several lines.

## 10. Round 2 accepted; the visible hints (2026-12-20)

**Accepted:** `20d7a2f`, `737b1d8`, `d6bf0dd`, and the Windows rule.
- The interface's words are elements in its own language, named through `aria-labelledby`.
- The user's part of a sentence is its own element.
- The guard is held tight.
- Red on `75de365`, green on the head. `span.visually-hidden` is excused as clipped by name and reason.

**Before the tag: a field never loses the words a sighted reader had.** Removing the placeholders took away
the only visible words of three fields: the empty section's hint, the Search box and the split dialog's
title field. A field whose only visible name was a placeholder breaks RFC-080 §5.4.2 (visible labels). A
placeholder was never a label anyway.
- **The Search box and the split dialog's title field** get a **visible label**: the `FieldWords` element,
  shown, before the field, in the interface's language.
- **An empty section** shows its hint as an element of its own, in the interface's language, beside the
  field and outside every `lang=""` element. It is shown only while the section is empty, and it is
  `aria-hidden`, because the field's name already says it.
- The layout check covers the three. A test checks that each field with `lang=""` has visible words in the
  interface's language, or a visible heading that names it.

## 11. Round 3 accepted; the last details (2026-12-21)

**Accepted:** `1d62ff1`, `d21489f`, `c90ce63`, `a28b365`, `92769b8`, `0173804`, `5ac05bb`.
- The three fields have words in sight, with a guard over every view in both languages.
- The Windows step `hints` has a red proof on `5cdcbd2`.

**Decided (the report's four questions), before the tag:**
1. **Search says its name once.** The panel's visible heading names the field (`aria-labelledby` points
   at it), and the label above the field goes. The guard accepts a visible heading as words in sight.
2. **The hint must not look like typed text** (owner's rule: the interface never misleads).
   - It is written in **the interface's font, not the writing font**, and in `--muted`, which is entered in
     the named grey list as de-emphasis (RFC-080 §5.4.5).
   - Its color is not its only difference (§5.4.1): the font and the ellipsis tell it apart too.
   - `--muted` already meets AA in every palette.
3. **One meaning of "empty": empty to the eye** (`trim().is_empty()`), by one helper that the hint and
   the "Start writing here…" paragraph both use. Today `# Empty\n\n# Other` shows the hint and not the
   paragraph.
4. **The harness is language-neutral.** Its start probe finds Quick Actions by an id or role, not by
   the English name, so Japanese can be photographed. The four screenshots are taken in Japanese too.

**Japanese:** "omriss" has a space on each side wherever it stands next to Japanese text, as the catalog
mostly writes it (16 against 7). A test checks the catalog.

## 12. Round 4 accepted (2026-12-21)

**Accepted:** `bd4caef`, `8f61fd7`, `8c5748c`, `5fc43d8`, `ef8f886`.
- Search is named by its heading.
- The hint does not look like typed text: the interface's font and `--muted`, with a Windows red proof.
- One meaning of "empty", which also caught the Preview.
- A language-neutral harness, with Japanese screenshots.
- "omriss" is spaced in Japanese, with a test.

**One small addition:** a level-2 test for the Preview's "nothing to show" on a body of blank lines, so
the one line that uses the helper there has a test of its own.
