# RFC-080: Readable for Older and Low-Vision Users

**Project:** omriss — Omriss Editor
**Milestone:** M16 — Readable and operable (0.19.0); §5.6 large-size layout M17 (0.20.0)
**Status.** Proposed
**Document type:** Detailed RFC design
**Primary audience:** Architect, UI/UX designer, Rust developer, QA engineer
**Depends on:** RFC-079, RFC-083
**Related RFCs:** RFC-030, RFC-059, RFC-060, RFC-061, RFC-081

---

## 1. Summary

Make omriss easy to see and operate for older people and people with low
vision, **without choosing one look for everyone**: follow each person's
system, let them adjust what the research says people need to adjust, keep
today's look as the default, and apply a fixed set of clarity rules that
remove ways to be confused.

Studied from the sources in §9 and approved by the owner on 2026-11-26
(plan: `.git-exclude/specs/omriss-plan-accessibility-keyboard-rtl-draft.md`).

## 2. Who this is for

- By 80, contrast sensitivity is typically 80% lower than at 20; blues and
  greens become harder to tell apart than reds and yellows [WAI-AGE].
  omriss's accent, links and focus ring are all blue.
- Significant vision loss: 16% at 65–74, 46% at 85+; tremor, arthritis and
  Parkinson's make small targets and precise pointing hard [WAI-AGE].
- Older users succeeded on 55% of tasks against 75% for younger users, made
  twice the errors, blamed themselves 90% of the time, and half kept written
  step lists for software they used [NNG].
- The best contrast and brightness differ between people, and for one person
  with fatigue and lighting [LV].

## 3. Findings (2026-11-26)

| Finding | Where |
|---|---|
| Base text 14px; 36 `font-size` declarations at 12px or below; Quick Actions' shortcut hints 11px, grey, italic, monospace | `crates/app/assets/style.css` |
| No way to enlarge text; the saved `font_size` is read by nothing | `crates/app/src/storage/settings.rs` |
| No in-app color choice; no high-contrast palette; nothing for Windows contrast themes (`forced-colors`) | `style.css:604` |
| Icon-only controls: Search `⌕`, Settings `⚙`, breadcrumb `↑`; unsaved changes shown by a red dot alone | `toolbar.rs`, `breadcrumb.rs` |
| Grey (`--muted`) used 46 times, including for status text, labels and hints | `style.css` |
| Toolbar icon buttons and row menus 24px | `style.css:217`, `:775` |
| **Plain file text: 12px monospace, never wraps** — sideways scrolling on every long line | `style.css:433-443` |
| "Zoom in" names moving into a section, in the UI and the docs | `crates/ui/src/i18n/en.rs:206`, `ja.rs:210`, `docs/src/keyboard-reference.md` |

## 4. Principle

**No look is best for everyone** (owner, 2026-11-26). Therefore:

1. **The person's system comes first** — color scheme, contrast preference,
   Windows contrast themes, reduced motion, the OS text size.
2. **What people need to adjust is adjustable** (§5.1), each choice separate.
3. **Today's look stays the default.**
4. **No combination of settings can make the app unusable**: choices are
   bounded, and every combination is in RFC-079's layout check.
5. **Clarity is not a setting** (§5.4): those rules hold in every palette and
   size.

## 5. Design

### 5.1 User choices

Few on purpose: options that are hard to set are not used [COGA 4.7.4]; more
than about five main choices overload [COGA 4.6.3]. Presented by RFC-083.

| Choice | Values | Why |
|---|---|---|
| Text size | 100 / 125 / 150 / 175 / 200% — text, controls and spacing scale together | the most common need [WAI-AGE, NNG]; WCAG 1.4.4 |
| Colors | Same as my computer / Light / Dark / Light, high contrast / Dark, high contrast | light vs dark is personal; high contrast is not the same as dark [LV, MS] |
| Font for writing | Sans-serif / Serif / Monospace — system fonts, none bundled | readers need to choose the face [LV 3.3.2] |
| Line spacing | Normal / Relaxed / Loose | [LV 3.4.1; WAI-AGE G188] |
| Wrap long lines | on by default | one direction of scrolling [LV 3.2.1; WCAG 1.4.10] — §5.5 |

### 5.2 Following the system

- `prefers-color-scheme`, `prefers-contrast: more`, `prefers-reduced-motion`
  (already honoured), `forced-colors`.
- **The OS text size** (Windows: 100–225% [MS]) must be honoured, never
  overridden. Whether WebView2 and WebKitGTK pass it to the page is
  **unknown and measured first**. If they do, the in-app size multiplies it
  and the layout check covers the product.

### 5.3 Palettes and Windows contrast themes

- **Palettes are data**: a set of color tokens per palette, each checked by
  RFC-030's contrast guard at its tier — 4.5:1 standard, **7:1** high
  contrast (WCAG 1.4.6). Four to start. Another palette later is a reviewed
  data change, added when a finding asks for it.
- **Windows contrast themes are not a palette.** Under `forced-colors:
  active`, the app uses the system colors (`Canvas`, `CanvasText`,
  `ButtonFace`, `ButtonText`, `Highlight`, `HighlightText`, `LinkText`;
  `GrayText` for disabled controls only) and stops drawing its own [MS].
  Tested in all four built-in Windows themes.

### 5.4 Clarity rules — every palette, every size

1. **Nothing by color alone** [WCAG 1.4.1; GNOME; WAI-AGE G14]. The unsaved
   marker carries a word. This also settles RFC-059 §6.4: the draft not yet
   applied and the document not yet saved are named differently.
2. **Visible labels**; an icon only beside a label and with one meaning
   [COGA 4.2.7, 4.5.6]. Search, Settings and the breadcrumb's Up get words.
   A tooltip is never the only place a name appears.
3. **Nothing important behind hover or a hidden menu** [COGA 4.3.2, 4.3.4;
   NNG].
4. **Undecorated text:** no informational text in italic or all caps [WAI-AGE;
   LV 3.3.3–3.3.4]; long text never justified or centred [LV 3.4.4]; nothing
   informational below 0.875 × the base size.
5. **Grey is for de-emphasis only** [LV 2.4.3; MS]. Every use of `--muted` is
   reviewed; status text, labels and hints use the full text color.
6. **Focus that cannot be missed and does not depend on blue:** the size WCAG
   2.4.13 describes, offset from the control, with a second contrasting edge.
7. **Targets** at least 32px at 100% and growing with text size (44px from
   about 137%, WCAG 2.5.5), with **space between adjacent targets** [NNG].
8. **Feedback near the user's point of regard** [LV 3.6.2]. Routine
   confirmations stay in the status bar (announced, `aria-live`). Anything
   that needs action — a failed save, a structure-change warning — appears
   beside the work it concerns and stays until dismissed or acted on.
   **Messages never blame the user** and say how to fix the problem [NNG;
   COGA 4.5.10]. Known cases: a failed save; a save the disk did not confirm
   (RFC-068 §9); a structure-change warning.
9. **Keep the user's place** when text size, colors or spacing change, and
   when a view is left and re-entered (plain file text, preview): the caret
   returns where it was and the focused section stays in view [LV 3.6.1].
   Found on Windows, 2026-11-26: leaving plain file text puts the caret at
   the end of the section. Likewise, reopening the search panel keeps the
   last query, so stepping through results does not mean retyping it.
   Committing an edit keeps the caret where the user left it (RFC-084).
10. **Words mean one thing** [COGA 4.4.1]. Owner decision 2026-11-26: the
    word **"zoom" is used for nothing**. Moving into and out of a section is
    "Open section" / "Up one level"; size is "Text size". The UI vocabulary
    is audited in both languages for terms only this application uses.
11. **Stability.** Controls stay where they are; additions go where users
    already look [NNG; COGA 4.2.2].

### 5.4a Icons beside words (owner, 2026-12-04)

The owner's request: icons on buttons, "as gentle and easy guides for users,
especially the unskilled around technologies". The research agrees on one
condition: **an icon helps recognition only beside its word.** Most icons have
no standard meaning, so an icon alone is a puzzle [NNG-ICON]. Older users have
more trouble with icons whose meaning is close to another's [UBC]. Larger
icons and text read better for them [AGE-SIZE].

1. **Every icon sits beside its word,** before it. Rule 2 is unchanged:
   never an icon alone, and never a tooltip as the only name.
2. **Only where a familiar picture exists:**
   - open (a folder);
   - save;
   - undo and redo;
   - search (a magnifier);
   - settings (a gear);
   - up one level;
   - preview;
   - plain file text;
   - hide and show the Document Map;
   - add, rename, move and delete a section.

   **A command with no familiar picture gets no icon,** rather than an
   invented one: an icon the user must learn is not a guide. The list is
   settled in the PR, one row per command with its reason, and Quick Actions
   has the same icons as the buttons.
3. **One meaning per icon, one icon per meaning,** across the whole app. The
   icons are one table in code, and a test forbids an icon on two commands.
4. **One set: Fluent UI System Icons, Regular style** (Microsoft, MIT):
   - it is drawn for interface sizes;
   - it is complete for the list above;
   - it looks native on Windows, where most users are.

   Only the icons used are vendored as SVG, and they are covered by
   `THIRD-PARTY-LICENSES.md` under RFC-089 §9.3.1's rule. **Not Adwaita**:
   its licence (CC BY-SA) is outside RFC-089's policy. **Not the Unicode
   glyphs used today** (⌕, ⚙, ↑): how they look depends on the installed
   fonts, and some fonts lack them.
5. **Drawn so every other rule holds:**
   - inline SVG in `currentColor`, so it follows every palette and Windows
     contrast themes (§5.3);
   - sized in `em`, so it grows with the text size;
   - at least 3:1 against its background (WCAG 1.4.11), checked per palette;
   - `aria-hidden`, because the word is the name;
   - placed on the start side. Icons with a direction (undo, redo, up) are
     reviewed for right-to-left in RFC-082.
6. **Commands only.** No icons in body text, messages or the status bar,
   where they would be decoration.
7. **This changes today's look for everyone.** It is a deliberate exception
   to §4 rule 3, by the owner's decision: it helps the people this release
   is for, and costs others nothing, because the words stay. Where the
   toolbar runs out of room, RFC-081 §3.3a's order applies.
8. **Validation:**
   - the layout check with icon and word at every size;
   - the 3:1 check per palette;
   - `forced-colors`;
   - the icon-table test;
   - **RFC-061's older participants are asked what each icon means before
     reading its word.** The research says to test icons with users of all
     ages. An icon that most of them misread is removed.

Sources: [NNG-ICON] Nielsen Norman Group, *Icon Usability*,
https://www.nngroup.com/articles/icon-usability/, and *Yes, Icons Need Text
Labels*, https://www.nngroup.com/videos/icon-text-labels/; [UBC] Leung et
al., older adults and mobile device icons (UBC, 2011),
https://www.cs.ubc.ca/labs/edapt/papers/leung2011.pdf; [AGE-SIZE] icon and
text size for older adults (Human Factors, 2021),
https://api.crossref.org/works/10.1177%2F00187208211061938; Fluent's
licence: https://fluent2.microsoft.design/iconography.

### 5.5 Plain file text

The plain file text view follows the text size, uses RFC-083's font and line
spacing, and **wraps by default**. Wrapping can be turned off for files whose
layout matters (wide JSON) — the need is real, so `line_wrap` becomes a
working setting rather than being deleted.

### 5.6 Layout at large sizes (M17, 0.20.0)

At 200% the two panes do not fit a 1080px window. Below a width measured in
`em`, the Document Map becomes a panel opened by a visible, labelled button —
never a hidden gesture — instead of squeezing the Writing Area. No horizontal
scrolling (WCAG 1.4.10).

## 6. Non-goals

- A free color picker, or font sizes beyond 200%: unbounded choices could
  make the app unusable (§4.4).
- Bundled fonts.
- A "simple mode" that hides features [COGA 4.9.3] — not asked for by any
  finding.

## 7. Validation

- Contrast guard: every palette, at its tier.
- RFC-079's layout check: every view × size × locale × palette × window size,
  plus WCAG 1.4.12 spacing.
- `forced-colors`: the four Windows contrast themes — owner.
- OS text size on Windows and GNOME — measured, then covered by the check.
- Focus visible in every palette — layout check measures ring size and
  contrast.
- **Real users** [COGA §1]: RFC-061 gains older and low-vision participants;
  the owner is arranging them. Their findings become layout-check rules.

## 8. Acceptance criteria

- WCAG 2.2 AA in every combination; AAA contrast in the high-contrast
  palettes; AAA target size from about 137%.
- Every §5.4 rule holds, each with a test or a recorded check.
- No horizontal scrolling at 200% in plain file text with wrapping on.
- The word "zoom" appears nowhere in the UI or the user documentation.

## 9. Sources (read 2026-11-26)

- **[LV]** W3C, *Accessibility Requirements for People with Low Vision*
  (First Public Working Draft, 2016), https://www.w3.org/TR/low-vision-needs/
- **[WAI-AGE]** W3C WAI, *Older Users and Web Accessibility*;
  *Developing Websites for Older People*, https://www.w3.org/WAI/older-users/
- **[COGA]** W3C, *Making Content Usable for People with Cognitive and
  Learning Disabilities* (2021), https://www.w3.org/TR/coga-usable/
- **[MS]** Microsoft Learn, *Text scaling*; *Contrast themes*; *Accessible
  text requirements*
- **[NNG]** Nielsen Norman Group, *Usability for Older Adults* (2019);
  *Usability for Senior Citizens: Improved, But Still Lacking* (2013)
- **[GNOME]** GNOME Human Interface Guidelines: accessibility, UI styling
- WCAG 2.2, criteria as named

Limits: [LV] is a 2016 draft; [NNG]'s figures come from websites. Apple's
guidelines could not be read (JavaScript-only pages).

## 10. Measured on Windows, by machine (RFC-091 PR 1, 2026-12-07)

Run `47723367318`, on `windows-latest` (Windows Server 2025):
- **Windows' text size: WebView2 follows it by scaling the whole page, not
  the text.** At 150 %:
  - `devicePixelRatio` goes from 1 to 1.5;
  - the computed `font-size` values are unchanged (body 14px, section text
    13px);
  - the screenshot shows every control larger.

  So the user's Windows text size and omriss's own text size (§5) multiply.
  The large-size layout (§5.6, 0.20.0) must hold at their product. Item 10's
  text sizes are checked with Windows at 100 % and at 150 %.
- **Contrast themes:** `forced-colors: active` and `prefers-contrast: more`
  are true under each of the runner's four classic high-contrast themes.
  - The screenshots show the UI following the theme: yellow window frame,
    white-on-black controls, bordered buttons.
  - Windows 11's four themes (Aquatic, Desert, Dusk, Night sky) are not on
    the runner, and are not checked.

## 11. Item 10 for 0.19.0: what is built, in what order (designed 2026-12-19)

§4–§5.5 hold as designed. This section rules on what they left open, and orders the work. **Wording:**
the interface says "Colors" (owner, 2026-12-19), in the dialog and everywhere.

### 11.1 Rulings

1. **A text size is offered only if the layout check passes at it** in the default window (1080 × 720),
   in both languages, with Windows at 100 % and 150 % (§10).
   - The two-pane layout at large sizes is §5.6, in 0.20.0. Until then, a size that does not fit is not
     offered, and is not half-offered either: principle 4 says no setting may make the app unusable.
   - Which of 125–200 % pass is measured in PR 2. The sizes offered, and those held for §5.6, are
     recorded here and in `known-limitations.md`.
   - Smaller windows at large sizes are §5.6's, and recorded likewise.
2. **The text size scales the root.** With every length in `rem` (RFC-079 §8.2), the text size is
   `html { font-size: <size>% }`, and the body keeps `0.875rem`. One rule, so text, controls and spacing
   scale together.
3. **GNOME's text size is measured first, as Windows' was** (§5.2, §10). PR 1 measures what WebKitGTK does
   with GNOME's "Large Text" (`text-scaling-factor` 1.25), on a private session, and records it here. If it
   multiplies, the layout check's matrix includes it, as Windows' 150 % is included.
4. **"Same as my computer"** follows `prefers-color-scheme` and `prefers-contrast: more`, and says what it
   is now ("currently: Dark"). **Light and Dark are today's two looks**, so today's look stays the default
   (§4.3). The two high-contrast palettes are new, at 7:1.
5. **The contrast test checks palettes as data** (`contrast_tests.rs`): every token pair a palette uses,
   at its tier, and 3:1 for focus rings, icons and control edges (WCAG 1.4.11).
6. **Windows' four classic contrast themes are checked by machine** (§7's "owner" is withdrawn, owner
   2026-12-05). In each theme, the Windows checks read that the page draws no colors of its own: every
   computed color is a system color, and focus and edges are visible. A build that draws its own colors
   fails. Windows 11's four themes are not on the runner and are recorded as unchecked.
7. **Storage:** `text_size`, `colors`, `writing_font` and `line_spacing` are new keys, under RFC-083
   §10–§13's rules. **`font_size` is read by nothing**, so it leaves `AppSettings`. An old file keeps it as
   an unknown key, which is kept and never read.
8. **Targets become asserted** in the layout check when PR 5 meets §5.4.7 (32 px at 100 %, 44 px from
   137 %). Until then they are recorded (RFC-079 §7.3).

### 11.2 Order: one PR each

| PR | What | RFC |
|---|---|---|
| 1 | Measure GNOME's text size in WebKitGTK (11.1.3) | §5.2 |
| 2 | Text size: the root rule, the dialog's Display group with text size always visible and each size written at its size, the place kept when it changes (§5.4.9), the layout check's size axis | §5.1, 11.1.1–2 |
| 3 | Colors: four palettes as data plus "Same as my computer", always visible in the dialog as sample text with its name; `forced-colors`; the focus ring (§5.4.6); the contrast test; the Windows themes check | §5.3, §5.4.6, 11.1.4–6 |
| 4 | Font for writing and line spacing (the Display disclosure). Plain file text follows text size, font and spacing (§5.5); its wrapping is item 9's | §5.1, §5.5 |
| 5 | The clarity rules: the unsaved marker in words; labels; nothing behind hover; undecorated text; the grey audit; targets (asserted from here); feedback beside the work; the place kept on leaving a view; "zoom" removed in both languages and the docs; stability | §5.4 |
| 6 | Icons beside words: Fluent Regular, vendored SVG, one icon table, its test, 3:1 per palette | §5.4a |

Each PR has the layout check over its new axis, the Windows checks with a red proof on the build before,
and its words in both languages. RFC-083's dialog (item 9) comes first, because PRs 2–4 add to it.

## 12. GNOME's text size, measured (PR 1, 2026-12-19)

The dev team measured WebKitGTK in a private X11 session. Nothing in the repository was changed.

| | 100 % | factor 1.25 ("Large Text") | factor 2 |
|---|---|---|---|
| `devicePixelRatio` | 1 | 1.25 | 2 |
| CSS viewport of a 1000×720 window | 1000×720 | 800×576 | 500×360 |
| computed sizes (root, body, section text, heading) | 16, 14, 13, 12 | the same | the same |

- **It is Windows' pattern (§10): the OS factor scales the whole page, and the text sizes do not
  change.** It reaches WebKitGTK through `Xft/DPI`, which GNOME's settings daemon sets from
  `text-scaling-factor`. The key alone, with no daemon, does nothing.
- **Not measured:** GNOME on Wayland with omriss on the Wayland backend.

**Ruling: the layout check covers the OS factor as a CSS viewport, so no further measurement is needed.**
Whatever a platform does with its factor, the page either gets a smaller CSS viewport or it does not:
- a smaller viewport is measured as one;
- no change is the unscaled case.

So §11.1.1 reads: a text size is offered only if the layout check passes at it at **1080×720 and
720×480**, the default window at 100 % and at 150 %. 864×576 (1.25) lies between them, and is in the
matrix too.

**Found by the measurement:** at factor 2, the default window is 540×360 in CSS. There, at omriss's own
100 %, the toolbar wraps onto two rows, the breadcrumb is cut, and the editor runs off the bottom. This is
the case today, before any text size. It is §5.6's (0.20.0). Until then PR 2 records it in
`known-limitations.md`, with the window size that works at factor 2.

**Keys for text size** are RFC-081 §12.1's: Ctrl++, Ctrl+- and Ctrl+0, as a set or not at all.

## 13. PR 2–6 accepted; round before the tag (2026-12-20)

**Accepted:** `a965a3f`, `7e0f1be`, `1d0171c`, `74b8351`, `aefa333`, `3fe2b59`, `7dfc308`, and the Windows-check
commits. Answers to the reports' questions:
- **Accepted as built:**
  - 175 % and 200 % held back;
  - a button's size in `rem`;
  - `font_size` gone;
  - the three system font stacks;
  - spacing as a multiplier;
  - the Display disclosure closed by default;
  - the 3 px focus ring and the stronger field edge;
  - "Same as my computer" reading Light when neither setting is present.
- **Icons:**
  - one Add picture for one meaning;
  - Move inside and Move out side by side with their words;
  - no picture for Quick Actions or the preview's back button;
  - the slot kept;
  - 1.25 em;
  - the container query.
- **Recorded as not done, with their reasons in `known-limitations.md`:**
  - asking people what the pictures mean (§5.4a.8): there are no participants;
  - Windows 11's own four contrast themes;
  - Sticky Keys.
- **§5.4.8's placement:** messages that need action stay until dismissed, and are announced. That they stand
  *beside the work* rather than in the status bar moves to §5.6 (0.20.0), which changes the layout anyway.
- **§5.4.10:** the vocabulary audit found "zoom". **"Quick Actions" keeps its name** in both languages
  (§5.4.11, stability: the name is in two releases and the docs).
  - **Found by the architect:** the Japanese has three names for the Writing Area (ライティングエリア,
    書くための領域, 書く場所). **It is 編集エリア, everywhere.**
  - The report lists the other terms only omriss uses, in both languages, for the architect to decide.

**Before the tag** (an independent review; 1, 3 and 5 confirmed by the architect):
1. **"Same as my computer" is drawn in the palette it names.** Dark, the computer's palette when no media
   query matches, is also written under `[data-colors="computer"]`. Today, with the OS dark and Light
   chosen, the swatch says "currently: Dark" and is drawn Light. A test draws each swatch under both OS
   schemes.
2. **The JSON value field follows the font, the line spacing and the text size**, as the other editors do.
   The style test names every editor.
3. **No color outside the palettes.** The danger hover tints (`rgba(255,122,122,…)`) are below 4.5:1 in Light
   (4.22, 4.29), and no test sees them, so they become palette tokens.
   - A test: no color literal outside a palette block, except in `forced-colors`.
   - A second test: every `var(--…)` the sheet uses is declared in every palette (`--panel-2` is declared in
     none).
4. **The three accent pairs below 4.5:1 in Light and Dark** (4.30, 4.15, 4.47) are fixed, by the smallest
   change of the accent or the tint that reaches 4.5:1. `BELOW_ITS_TIER` is then empty. §8 asks AA in
   every combination, including today's look.
5. **The text size is right at the first paint.** The sheet's `html { font-size: 100% }` comes later than
   the head's rule and beats it.
   - The root size is set in one place, a custom property the head sets and the sheet reads.
   - The Windows next-start check reads the root size before any effect has run.
6. **The place is kept when line spacing changes**, as for text size (§5.4.9).
7. **The caret returns where it was** on leaving the plain file text and the Preview (§5.4.9; found by the
   owner on Windows, 2026-11-26).
8. **The Windows audits cover more than the editor**: forced colors, undecorated text and targets also run
   with Settings open, on the Preview and on the overview.
9. **R3, nothing behind hover:** a source test that no `:hover` rule shows content (`display`,
   `visibility`, `content`, `opacity` from 0).
10. "colour" becomes "color" in the test name and the sheet's comments (owner's spelling).

## 14. Round 2 accepted (2026-12-20)

**Accepted:** `151aef3`, `a093e50`, `d7b6751`, and the Windows steps (`e1cb672`, `0adef3d`).
- Every color is a palette token, and every pair meets its tier. `BELOW_ITS_TIER` is empty.
- The size is right at the first paint, and the place and the caret are kept.
- The audits cover Settings, the Preview and the overview. Each has a red proof; the overview's was found
  weak and fixed.

**The colors are confirmed as chosen.** Each is the smallest change that reaches 4.5:1:

| Token | Dark | Light |
|---|---|---|
| accent | `#58a9ff` | `#165fb1` |
| danger | — | `#b53629` |
| `--danger-soft`, `--panel-2`, `--scrim`, `--shadow`, `--shadow-deep` | as reported | as reported |

A step that stops at its first finding is accepted. A red run names one cause, and the next run names the
next. Item 10 is done, except what §13 records as not done.

## 15. 0.20.0 item 4: the layout at large sizes, the toolbar's overflow, and messages beside the work (opened 2026-12-29)

There is one layout pass for three things, designed against each other:
- §5.6: the two panes at large sizes. Below a width measured in `em`, the
  Map becomes a panel opened by a visible, labelled button. There is no
  horizontal scrolling.
- RFC-081 §3.3a: when the toolbar runs out of room, its buttons move into
  Quick Actions. The Quick Actions button is the last to go.
- §5.4.8: messages that need action stand beside the work, not in the
  status bar.

**The investigation comes first** (ordered 2026-12-29). The dev team
measures and does not design. Using the layout check, in both languages,
it reports:
1. **The matrix:**
   - every text size the code knows (100–200 %);
   - the default window at Windows 100 % and 150 %, 864×576, 720×480, and
     540×360 in CSS (factor 2).
   
   For each cell:
   - does the toolbar wrap;
   - the Map's width and the Writing Area's;
   - does anything run off the window or scroll sideways;
   - is the breadcrumb cut.
2. **Which sizes are held back today, and why**, as `known-limitations.md`
   and RFC-080 §11 record them.
3. **The toolbar:** every button, its order, its width in `em` with and
   without its word, and the width at which each cell first wraps.
4. **Every message that needs the user's action:** where it shows today
   (the status bar, a banner, a dialog), how long it stays, and how it is
   announced.
5. **What the Map needs** to be a panel: its focus and keys (F6, F9, RFC-081
   §12.1), its hidden state (RFC-087), and the drag and drop (RFC-092).

The design is §15.1, written from that report.

### 15.1 The design (2026-12-29, from the investigation; review 156)

The facts are the dev team's:
`.git-exclude/review-request/080-large-layout-investigation/README.md`,
with `matrix.md`.
- The toolbar's natural width is about 66 rem in English and 76 rem in
  Japanese, at every size. It is wider than the default window from 125 %
  (English) and already at 100 % (Japanese).
- Taking off the words still leaves 51 or 61 rem, so **the words are not the
  problem. The number of buttons is.**
- The Map is 16.25 rem and never yields: 48 % of the window at 200 %.
- **Height goes first**, because the toolbar wraps: at 200 % and 720×480 it
  takes 68 % of the window.
- Messages that wait are in three places, and the two that need action are
  at the bottom.
- Hiding the Map is what makes 200 % usable today, and nothing tells the
  user so.

**1. The toolbar is always one row.**
- **A button never loses its word** (§5.4a, rule 1). When there is not room,
  buttons leave whole, in a fixed order. First to leave: Forward, Back,
  Open recent, Save As, Redo, Search, Undo, Open, Save, Settings.
  **Quick Actions never leaves** (RFC-081 §3.3a). The order puts what has
  another way (keys, the breadcrumb's Up) before what a newcomer needs.
- **Mechanism: CSS container queries** on the toolbar (`container-type:
  inline-size`). The thresholds are in `rem`, one set per language, from the
  measured widths with a margin for platform fonts. It is pure CSS, so the
  layout check, which runs no page script, sees exactly what ships.
- **The thresholds cannot drift.** A layout-check rule:
  - requires one row in every cell of the matrix;
  - requires each threshold to be at least the measured width of what stays.
  
  A longer word or a new button then fails the check; it never wraps
  silently.
- **First, before building:** verify container queries with `rem` lengths on
  WebView2 and on WebKitGTK (the oldest version the Flatpak runtime and the
  supported distributions give). If either lacks them, stop and report.

**2. Quick Actions lists the toolbar first.** On an empty query its first
group is "Toolbar": every toolbar command, in the toolbar's order, always.
This does not depend on which buttons have left. A button that has left is
found where every button is always found. Nothing else needs to know which
ones left.

**3. The Map becomes a panel in a narrow window** (§5.6).
- **Narrow** means narrower than **44.25 rem**: the Map (16.25) plus the
  Writing Area's least width (28 rem, about 55 characters).
  - At 100 % that is 708 px, at 150 % 1062 px. So the default window stays
    two-pane up to 150 %, and is narrow at 175 % and 200 %.
  - One page script measures it (width ÷ the root's font size, on resize and
    on a text-size change) and tells omriss over the one-way answer channel.
    omriss sets `narrow` on the body. The layout check sets the class by the
    same rule, which a unit test holds.
- **In a narrow window:**
  - The Map starts closed, showing RFC-087's strip ("Show the Document Map",
    with its word), whatever the saved choice.
  - The strip, F9 or "Go to Document Map" opens it as a **panel over the
    Writing Area's start edge**, between the toolbar and the status bar.
    Its width is the smaller of 16.25 rem and 85 % of the window. It never
    squeezes the Writing Area.
  - It has its own visible "Close" button with its word.
- **Opening and closing the panel is not written to settings.** The saved
  choice is for wide windows, and applies again when the window widens.
  (This also means a narrow window never writes the settings file for a
  panel.)
- **It closes on:**
  - Close, F9, or Esc (when no drag and no row menu is open);
  - opening a section from it (a row's click or Enter);
  - a click outside it while no drag is on.
- **It stays open on:**
  - a drop (the user is arranging);
  - a release outside the tree, which cancels the drag (RFC-092 D2) and
    nothing more;
  - focus leaving it.
- **Focus:**
  - opening puts focus on the current row;
  - closing returns focus to where it came from (the strip, or the Writing
    Area when it was opened by key);
  - F6 includes the panel while it is open.
- **For a screen reader:** a labelled `complementary` region, not a modal
  dialog. Nothing is trapped; it is a side panel that happens to overlap.

**4. Messages that wait stand beside the work** (§5.4.8).
- One region at the top of the Writing Area's column, under the breadcrumb,
  holds every message that waits, newest first:
  - the status line's errors and the unconfirmed save (items 1 and 2);
  - the structure notice (3);
  - the settings notices (4).
- Each keeps its Dismiss and its role and announcement as today. Those are
  already right; only the place changes.
- The status bar keeps the routine line only (item 8).
- If the region is taller than a third of the column, it scrolls within
  itself, so it can never take the page.

**5. Then 175 % and 200 % are offered.** Once 1–4 pass:
- `TextSize::OFFERED` gains 175 and 200.
- The held-back test becomes "every offered size fits": **0 findings in the
  whole matrix**. That is 4 windows (540×360 included), 5 sizes and 2
  languages, in the views `writing`, `map-hidden`, `overview` and
  `dialog-unsaved`, plus the panel open and a waiting message.
- `known-limitations.md` is corrected, including the two sentences the
  measurement did not reproduce.

**6. The breadcrumb's ellipsis stays.** Its whole text is in its title, and it
is not a finding.

**7. Validation:**
- the matrix is a gate (5);
- Level 2:
  - the panel's state, closing rules and focus return;
  - the narrow rule;
  - the toolbar group in Quick Actions;
  - the region's order and roles;
- **Linux GUI:** open, close and the focus rules with the real keyboard and
  pointer, and a drag inside the panel;
- **Windows** (RFC-091 §3.2): 200 % in the default window. The toolbar is
  one row, the Map opens from the strip as a panel, and Quick Actions shows
  the toolbar group. Red on today's build.
- A mutation for each rule.

**8. Order, one PR each:**
- PR 1: the toolbar (1, 2), with the engine check first;
- PR 2: the panel (3);
- PR 3: the region (4);
- PR 4: offering 175 % and 200 % (5), with the documents.

### 15.2 PR 1 reviewed: the owner's ruling at 100 %, and PR 1b (2026-12-29; review 157)

PR 1 (`7eee764` to `651fd26`) is sound. It verified the engine first, the
thresholds come from measurements on three engines, and every rule fails
before and passes after. Two things change it before it lands.

**1. The owner's ruling (2026-12-29): at 100 % the toolbar is today's.**
- As built, Back and Forward left the default window in English at 100 %.
  Open recent left too in Japanese, and in Windows' 1008 px default window.
- The owner chose today's look at 100 %: every button stays, and the toolbar
  wraps to a second row where it must, as before.
- One row, with buttons leaving, applies **only above 100 %**, where a
  wrapped toolbar takes the height the writing needs (§15, 68 % at 200 %).
- This amends §15.1 item 1 ("always one row").
- **Mechanism:**
  - The page script that applies the text size (`document_text_size.rs`)
    sets `data-text-size="<percent>"` on the root, beside `--root-size`.
  - The leaving rules apply only under
    `html[data-text-size]:not([data-text-size="100"])`. A root without the
    attribute (before the script runs, or on an engine that never runs it)
    gets today's toolbar. **The safe state is the default.**
  - The layout check writes the attribute with the size, from one helper,
    so its two copies of `html{font-size:…}` become one.
- **The rules follow the ruling:**
  - At 100 %: every one of the ten buttons is in the toolbar, Quick Actions'
    button is inside the window, and nothing scrolls sideways (a second row
    is allowed).
  - Above 100 %: one row, as built.
  - The matrix, the Windows item (red on today's build at 150 %) and Level 2
    all say this.
  - `regress-commands.sh` presses the Back button again.
  - `regress-icons.sh` names Back and Forward again: the coverage PR 1 had
    to drop comes back.

**2. Found in review.**
- **Focus must never be lost to a button that leaves.** A text-size change
  can now take buttons away (Ctrl++ from 100 % to 125 %), as can a narrower
  window. If the focused button leaves, `display: none` drops focus to the
  page body, and a keyboard or screen-reader user loses their place.
  - **Rule:** when the focused button leaves, focus moves to Quick Actions'
    button, where that command is now found.
  - A focus return to a button that has left (a dialog closing) goes there
    too, not to the Writing Area. It is one rule for both.
  - The page script watches the toolbar's size and tests whether a box is
    drawn (`getClientRects().length`), on both paths.
  - **Linux GUI:** focus Back at 100 %, press Ctrl++ in a window where Back
    leaves at 125 %, and focus is on Quick Actions' button. Also: open
    Settings from its button, narrow the window until Settings leaves, close
    with Esc, and focus is on Quick Actions' button.
- **Every language is named; none is a silent default.**
  - English's rules say `:lang(en)`, not `:not(:lang(ja))`.
  - The threshold test and the one-row rule iterate `Locale::ALL`, so each
    locale must have exactly ten rules. A new language (RFC-082) fails the
    check until it has its own measured thresholds. Until then, it gets the
    net (a second row), never a cut button.
- **The comments say what is true:** the style sheet's "always ONE row"
  becomes "one row above 100 %".

**Decided from the report's §7:**
- **The 3 rem margin stands.** It is what WebKitGTK with DejaVu Sans
  measures to need. A margin per platform would need a platform class, which
  is not worth it now that 100 % is today's.
- **The Toolbar group lists each command once**, out of its area group, and
  is the same whichever buttons have left. A stable list is the point:
  - it says the same thing at every size;
  - "New" is found by typing, or under File.
- **The oldest WebKitGTK we support:**
  - the Flatpak runtime's (RFC-074);
  - the security-updated packages of the supported distributions.
  
  All measured are 2.50 or newer, and pass. An older engine ignores
  `container` and gets today's wrapping toolbar. `known-limitations.md` says
  so in PR 4.
- **Windows' 1008 px default window** is not tuned for: above 100 % it loses
  what the thresholds say, in one row.

**Landing:** PR 1 and PR 1b are pushed together, after PR 1b is accepted.
`main` on GitHub never carries the toolbar the owner ruled out.

### 15.3 PR 1b accepted; PR 1c: the gate comes from the size's own source (2026-12-30; review 158)

**PR 1b is accepted:** `52a6ad2`, `0201782`, `974599f`.
- At 100 % the toolbar is today's (Windows: two rows, all ten).
- Focus goes to Quick Actions' button when the focused button leaves, by a
  narrower window or a text size. It does the same when focus would return
  to a button that has left.
- Every language is named.
- 13 mutations are caught. The two that were first missed were traced to the
  tests, not the code, and the tests were corrected.
- Windows: green, and red on PR 1's build and on a broken focus.

PR 1 and PR 1b land now: the toolbar the owner ruled out never reaches
`main` on GitHub.

**Corrections to §15.2:**
- **"Ctrl++" was wrong.** omriss has no text-size key yet (RFC-081 §12.1 is
  not built). The cases are a narrower window, and a text size changed in
  Settings with a dialog open. Both are tested on Linux and Windows.
- **§15.2's mechanism splits one fact across two writers.** The head sets
  the size the window opens at (`text_size_head`). Only the later page
  script sets `data-text-size`. So a window that opens at 125 % or 150 %
  starts as "125 % with no gate": a wrapped toolbar that then jumps to one
  row. That jump is the dev team's report §7.2, and its cause is the
  design, not the build.
  - Every launch shows it to exactly the users this item is for.
  - It is the kind of state a clean design does not allow to exist.

**PR 1c: the gate is drawn by the toolbar, from the size's one source.**
- The `Toolbar` renders `data-text-size="<percent>"` on `.toolbar` itself,
  from the app's text-size signal. That is the same value the head and the
  page script take the size from.
- The page script stops writing the attribute. The size has its writers
  (the head and the script); the gate has one (the render).
- The first render already has it, so no frame shows the wrong toolbar.
- The rules read `.toolbar[data-text-size]:not([data-text-size="100"])`.
  An attribute that is missing still means today's toolbar.
- The focus script watches that attribute on the toolbar instead of on the
  root.
- **The layout check:**
  - For an offered size, the attribute comes from the render itself: the
    app is rendered with that size in its settings.
  - Only 175 % and 200 %, which are not yet a `TextSize`, have it set by
    the check's one helper, until PR 4 offers them and removes that.
  - Level 1 holds that the toolbar renders the signal's percent for every
    `TextSize`, and that the first render at 125 % has it. Red on PR 1b.
- **Linux GUI:** launch at 150 % with the settings file saying so. The
  first window the check can read has the toolbar in one row. Red on PR 1b
  where the timing shows it; if it never does, the Level 1 test is the
  proof.
- A mutation for each.

### 15.4 PR 1c accepted; PR 1d: the red toolbar cell on `main` (2026-12-30; review 159)

**PR 1c is accepted:** `229949f`.
- The gate is drawn by the `Toolbar` from the text-size signal, in the first
  render. Nothing else writes it.
- The rules and the focus script read it on `.toolbar`.
- The layout check takes it from the render for every offered size. Only
  175 % and 200 % set it through one helper, which goes in PR 4.
- Level 1 is red on PR 1b (Q1, Q2, Q6).
- Windows is green `52650316498`, and red on PR 1b's build `52650318704`.

**Decided from the report's §6:**
- **The focus fallback stays.** When the engine itself says focus left a
  toolbar button that has no box (`focusout`), `keepPlace` looks again. The
  engine's own event is the surest signal there is, so this is the right
  place for the rule, not a patch on it. Why the attribute's observer alone
  sometimes saw the button still drawn under load is not established, and it
  is recorded so.
- **The size's two writers** (the head, then the script on a change) stay as
  they are. The one-frame mismatch is possible only while the user changes
  the size in Settings. That is a re-layout they asked for, under a modal
  dialog, with nothing to act on in between. Rendering the root's size from
  the app would move the scroll-keeping, which needs the size before and
  after. That costs more than a frame nobody can use.

**`main` is red** (CI `52631178186`, on `175f00f`, layout job).
`assert_the_toolbar_is_one_row_above_100_and_todays_at_100_in_every_cell`
read Quick Actions at −10.5..201 in a window 540 wide:
- the cells were `writing` and `dialog-unsaved`, English, 200 %, 540×360;
- `vw` was 540, the toolbar had one row, and it had no sideways scroll of its
  own.

This is the "flake" of PR 1b's report (§6, ja, −87.6), now with the right
window width. So **the retry PR 1b added (taken again when `vw` is not the
window's) did not find its cause**. A button shifted about 320 px left,
with a toolbar that does not scroll, points at an ancestor scrolled sideways,
probably the page. That cell is a held-back size, where the page is known to
overflow (§15, +81 px) until PR 2 and PR 4.

**PR 1d, before anything else is pushed:**
1. **Find the cause** and do not mask it. At each reading, record:
   - the page's `scrollX` and `scrollWidth`;
   - the toolbar's box;
   - the focused element;
   - which view was read before it in the same page.
   
   Reproduce under load, the way CI runs.
2. **If an ancestor is scrolled sideways:**
   - The toolbar rule judges the toolbar in its own terms: Quick Actions
     inside the toolbar's box, and the toolbar as wide as the window.
   - The page's sideways scroll stays a finding of the matrix and of "every
     offered size fits" (PR 4), where it belongs.
   - The check starts every reading from a page scrolled to its start, so
     no reading depends on what was read before.
3. **If it is anything else,** report before changing a rule.
4. **The retry.** If the cause explains PR 1b's −87.6 reading, the retry is
   removed. If it does not, the report says what a wrong `vw` was, or the
   retry is removed anyway. No retry stays whose reason is not known.
5. **Proof:**
   - the layout job green on CI three times;
   - the failing state reproduced locally before the change, and not after.

PR 1c and PR 1d are pushed together after PR 1d is accepted. `main` stays
red until then, which is the true state.

### 15.5 PR 1d accepted; an investigation: a page 80,000 px wide (2026-12-30; review 160)

**PR 1d is accepted:** `c7b5883`, `833111e`.
- **The cause is found.** The page (`html`) was scrolled sideways by 319 px.
  The toolbar was whole and one row, and it was read in page coordinates.
  - The same scroll gives PR 1b's −87.578125 in Japanese and CI's −10.5 in
    English: one cause for all three.
  - Before the fix: 26 of 60 readings bad under load locally, and 3 of 3 CI
    jobs red (`52655711027`). After: 0 of 60, and 3 of 3 green
    (`52656316130`).
- **The toolbar is judged in its own terms:** Quick Actions inside the
  toolbar's box, and the toolbar as wide as the window. Windows uses the same
  rule.
- **Every reading starts at scroll 0**, in the same script as the reading.
- **PR 1b's retry is removed.** Its stated reason (`vw`) was wrong, and the
  scroll explains its reading exactly.
- Five mutations are caught. One was first not caught and one was falsely
  caught, and both tests were corrected.

**Not accepted: the report's §5.1, "that is already the known overflow".**
The page's `scrollWidth` was **80,540 px** in English and 66,710 px in
Japanese. The overflow §15 measured in the same cell (200 %, 540×360,
`writing`) was **+81 px**. Tens of thousands of pixels is not that overflow.
Something in the page is as wide as a long line, and it is outside the Writing
Area's own scrolling. In the product, a page that wide could slide the whole
window sideways, toolbar included, while the user types a long line with
Wrap long lines off. Before PR 4 offers 200 %, and before anyone relies on
150 % in a small window (offered today), it must be known.

**PR 1e: investigation. Measure, do not fix.**
1. **What element** makes `html` 80,540 px wide: its selector, its box, and
   why it is not contained by the Writing Area's scrolling.
2. **Where it happens:**
   - every offered size and the held-back ones;
   - the four windows, both languages;
   - Wrap long lines on and off;
   - the views of the matrix.
   
   Why did §15's matrix read +81 in this cell, and 80,540 now? Is it a change
   since §15 (PR 1c renders the app at the size in its settings), or a
   difference in what was read?
3. **Whether the product scrolls sideways:**
   - on Linux (WebKitGTK, scripts/gui) and Windows (WebView2), at an offered
     size, in the smallest window it is offered in;
   - type a long line with Wrap long lines off;
   - read the page's `scrollX` and the toolbar's box, with a screenshot.
4. **Why the page scrolled by 319 px:** the focused field, the caret, or
   something else. Only if it follows from 1–3; it is not the subject.
5. **Whether `measure.js` would see it:** does a page wider than the window
   count as a finding at an offered size, and for `html` and `body` as well
   as inside the panes? Reading every reading from scroll 0 (PR 1d) must not
   have made a wide page invisible.

**Also recorded (report §5.2):** the layout job takes 13 to 28 minutes on CI,
against about 3 minutes locally. That is watched, not acted on now. PR 4
adds cells, and the job's time is judged there.

### 15.6 PR 1e accepted; PR 1f: the check's own result never in the page (2026-12-30; review 161)

**PR 1e is accepted:** `a40723e`, an investigation with measuring tools and
two assertions.

**The 80,540 px was the layout check's own result line.** `pre#omriss-layout`
holds `measure.js`'s JSON as one long line, in `body`, after `#main`.
- The page itself is 608 px in that cell. Its overflow is +68 (`div.body`),
  which is §15's +81 less the toolbar that PR 1 made one row.
- In 1,640 cells (41 views, two languages, five sizes, four windows), no page
  is wider than its window at an offered size. Every wide page is at 200 %
  in 540×360, and every one has findings.
- **The real app does not slide sideways at an offered size.** That was
  checked with a 5,300-character line typed at its end, Wrap on and off, in
  both languages:
  - Linux (WebKitGTK), 48 of 48: Quick Actions' gap from the window's right
    edge is one value per size, in every window;
  - Windows (WebView2), 48 of 48: `scrollX` is 0, the page is exactly as wide
    as the window, and the field scrolls itself.
- **The 319 px scroll** is the page scrolling itself under load, only where
  it is wider than its window and only within its range. Why 319 exactly is
  not established, and does not need to be: at an offered size the page
  cannot scroll.
- The report corrects its own PR 1d claims.
- It found that its mutation script restored files without changing their
  time, so cargo could keep a mutated build. It re-ran PR 1d's five from
  clean builds.

**Decided:**
1. **The check's own result is never part of the page.** Taking it out
   before each reading, as `matrix.js` and `page_scroll.js` do and
   `toolbar_rows.js` forgot to, is a rule every new script must remember.
   That is the cause of this whole round.
   - The result is written into an element that has no box:
     `<script type="application/json">`, which the dump keeps and the engine
     never lays out.
   - The take-out code goes from every script.
   - A test holds that the result's element has no box and that `html` is
     as wide as the page's own content.
2. **A page wider than its window is a finding of `measure.js` itself.**
   `html`'s `scrollWidth` is compared with its `clientWidth`, so the finding
   does not depend on the cause being inside `#main`. That is held by
   construction, not by knowing where causes can be.
   - It adds a finding only where findings already are (200 % in 540×360).
   - A test puts a wide box outside `#main`, which is not a finding today,
     and red before.
3. **The mutations of PR 1, PR 1b and PR 1c are re-run from clean builds**
   (M1–M13, P1–P13, Q1–Q7, C1b–C4), for the reason the report gives. Every
   one must be caught again. Any that is not is reported, with the test it
   needs.
4. **Tools:** `scripts/gui/measure-wide-page.sh` and the Windows `widepage`
   item stay, as measurements. In PR 4, "the page is as wide as the window"
   becomes a Windows gate at every offered size, in the real WebView2.
5. **Below the default window** (WebView2 client 704 and 524 px, findings at
   125 % and 150 %): recorded, not findings. The app's default window is
   1080 logical px, 720 in CSS at Windows 150 %. The runner's 1008 px is its
   1024 px screen.

**Found, and ordered first:** an omriss **SIGSEGV at launch** in PR 1e's
Linux runs. It is a call through a null function pointer, from
`gtk_main_do_event` in tao's event loop, with no omriss frame on the stack.
It happened once in about 36 launches. The Flatpak `forward` failure of
`52631174055` may be the same. The investigation is
`.git-exclude/tasks/dev-team/032-investigate-a-crash-at-launch-in-gtk.md`.

### 15.7 PR 1f accepted (2026-12-30; review 163)

**PR 1f is accepted:** `db2a031`, `69b746a`, `cd6f1ec`.
- **The check's result is data, never a box.** One `leave()` writes it as
  `<script type="application/json">`, with `<` escaped. One `left()` reads it.
  The take-out code is gone.
  - A test holds that it has no box and that the page is as wide as its
    window.
  - A test holds that a result containing `</script>` comes back whole.
- **`measure.js` judges `html`'s own width (`wider html +N`).**
  - A wide box outside `#main` is now a finding, scrolled or not.
  - In the 1,640-cell sweep it appears in exactly the 74 wide cells, and
    adds no finding anywhere else (507 before and after). The sweep asserts
    this cell by cell.
- **The mutations of PR 1, 1b and 1c were re-run from clean builds.**
  - 32 caught.
  - **P12 / C1b was not caught, and PR 1c's "caught" was most likely the
    stale build.** In Chromium the engine's own `focusout` (Q7's path) also
    tells the script, so the gate's observer was never the only path a test
    could see.
  - **The third form of the focus test is accepted** (`69b746a`): no resize
    observer, and the engine's `focusout` stopped. There, only the gate's
    observer can move focus. That is the case for an engine that says no
    `focusout`, which WebKitGTK may be. It is caught now (C1c).
  - M11, P10, Q4 and the old P12 no longer exist in the code. They became
    C2, Q6 and Q4b, and the report says so.
- **Windows:** green `52710989237`; red `52711047255` (PR 1's build) and
  `52711050622` (focus broken). Every item that runs `measure.js` in the real
  WebView2 passes: 122 pass (`52714625466`).

**PR 1 is complete.** The toolbar is one row above 100 % and today's at 100 %,
and no button is ever squeezed or cut. Focus is never lost. The check measures
the page and only the page. Next is **PR 2: the Map as a panel in a narrow
window** (§15.1 item 3), which is unchanged by PR 1's rounds.

### 15.8 PR 2 accepted; PR 2b (2026-12-30; review 165)

**PR 2 is accepted:** `9f8eb70`, `47b6c2f`, `422d1e4`, `77b640a`, `c92b19e`.
The Map is a panel below 44.25 rem.
- It opens over the Writing Area, which does not move to the pixel in any
  narrow cell. It has its own Close. Nothing about it is written to
  settings.
- It closes and stays open exactly as §15.1 lists.
- The keyboard goes in and comes back. It is a labelled `complementary`
  region.
- **Evidence:**
  - Linux GUI: 19 results, and red on today's build;
  - Windows: 9 of 9, and red on today's build (`52749446495`);
  - CI: every job green (`52750175232`);
  - mutations from clean builds: 24 of 25 caught.
- **M12 is an equivalent mutant.** The page's capture-phase Esc takes the
  key first during a drag. The panel's own guard stays, as the rule stated
  where it applies.

**Decided from the report:**
1. **`MapPanel { Closed, OpenFromStrip, OpenByKey }`, the claim on the
   element as it is added, a row's click closing like Enter, and the one
   capture-phase `pointerdown` judged in Rust** are all accepted as built.
2. **The held-back test reads the whole matrix.** That is §15.1 item 5's
   criterion for offering a size (0 findings in all four windows, 540×360
   included), so it is the right reading, not a loosened one. 175 % has 0
   findings in the three default windows and 80 at 540×360. PR 4 decides
   from these numbers.
3. **The first frame (report decision 3) is not left to chance.** This is
   PR 1c's principle again: a window that opens narrow must not first draw
   the two panes and then collapse them.
   - The shell knows the saved inner width (logical px) and the text size
     at start. Its start state is `is_narrow(width, root_px)`, by the same
     rule.
   - The page script stays the authority and corrects it.
   - The guess can be wrong only where Windows' own text size zooms the
     page (§10), which the shell cannot see. Even then the page corrects it
     within its first answer, which is no worse than today.
4. **Every check renders each window's own markup** (report decision 8).
   The palette, writing-choice and base-comparison checks still render one
   wide markup per view, so in a narrow window they check a layout the
   product never shows. They go through `markup_in`, by construction.

**PR 2b:** items 3 and 4.
- Item 3: a Level 1 test that the start state is the rule's answer for the
  saved size and text size, and a mutation.
- Item 4: one helper for every check, and a mutation that bypasses it.

**Found in PR 2, not PR 2's:** a defect in RFC-092's drag, fixed first
(RFC-092 §12.4).

### 15.9 PR 2b accepted; PR 3 (2026-12-31; review 167)

**PR 2b is accepted:** `aca781d`.
- **The first frame is the rule's answer.** `narrow_at_start` uses the
  window as it is asked for: saved or default, held to the monitor, or the
  monitor's width when the window is maximized. It uses the saved text size.
  An unknown monitor means today's start state.
- **Every check gets its page through `markup_in`, for the window it
  measures in.**
  - This is held by construction: the renderer is private and the sources
    are read.
  - It is held by effect: more than 40 narrow and 40 wide pages, each
    `narrow` exactly where `is_narrow` says.
  - The dump writes a file per window. The compare warns honestly when its
    base predates this.
- Ten mutations from clean builds, all caught.
- **Recorded:** the first frame in the real WebKit is not captured.
  `NarrowAtStart` stays, as the layout check's seam.

**PR 3: messages that wait stand beside the work** (§15.1 item 4), as
designed.
- One region at the top of the Writing Area's column, under the breadcrumb.
  It holds every message that waits, newest first:
  - the status line's errors and the unconfirmed save;
  - the structure notice;
  - the settings notices.
- Each keeps its Dismiss, its actions (Save As on a failed save), its role
  and its announcement. Only the place changes.
- The status bar keeps the routine line.
- The region scrolls within itself when it is taller than a third of the
  column.
- **The panel (PR 2):** the region is in the Writing Area's column, so an
  open panel covers its start edge as it covers the text. A message that
  arrives while the panel is open must still be announced, and still be
  reached by F6 and by Tab.
- **Validation:**
  - Level 2 for the order, roles and Dismiss of each kind;
  - the layout check for the region at every offered size and window,
    including a tall region that scrolls itself;
  - Linux GUI: a failed save's message beside the work, read by AT-SPI,
    Save As from it, Dismiss;
  - Windows: the same message in WebView2. Red on today's build;
  - a mutation for each rule.

With PR 3 come two small items:
- RFC-092 §12.4.1's GUI step for mouse selection;
- the harness's readers ask for a character count only of objects that
  list `Text` (`atspi_probe.py`, `atspi_text.py`, and any other reader that
  does the same, checked one by one, review 168).

### 15.10 PR 3 accepted; PR 3b: a message is never covered, and its announcement is measured (2026-12-31; review 169)

**PR 3 is accepted:** `9095aa8` to `8a8c0fb`.
- **One region under the breadcrumb, newest first in the page as well as to
  the eye.** It holds the failed and unconfirmed saves, the structure notice
  and the settings notices.
- Each kind keeps its Dismiss and its Save As. The status bar keeps the
  routine line.
- **Sticky, and at most a third of the column (`cqh`).** Both are accepted.
  Without `sticky`, a short window scrolled a message out of sight, which
  the layout check showed.
- **Evidence:**
  - Level 2: 16 tests;
  - layout check: 72 cells;
  - Linux GUI: five cases, red on today's build;
  - Windows: 4 of 4, red on today's build (`52876531887`);
  - CI green (`52878294833`);
  - 25 mutations from clean builds, plus GUI mutants. Two were first not
    caught, and both are caught now.
- **RFC-092 §12.4.1 is done.** The selection step selects page text (the
  heading) as well as a field line, because a textarea's own selection never
  passes `selectstart`. D3 is red in the GUI.
- **The harness's readers** ask for characters only of objects that list
  `Text`. CRITICAL lines went from 22 to 0.

**Two things a person meets, found in review:**

1. **The panel covers the message.** With the Map open as a panel, a
   message that arrives stands under it: its first words and its buttons
   are hidden. That was §15.9's own wording ("covers its start edge as it
   covers the text"), and it was wrong.
   - The text can wait under a panel the person opened. A message that
     arrived afterwards and needs their action cannot: a message you cannot
     see is one you cannot act on with the pointer.
   - **Rule:** a message that waits is never covered. Its words and buttons
     are whole and can be pressed while the panel is open. The panel's own
     Close stays whole and can be pressed too. The Writing Area does not
     move.
   - The mechanism is the dev team's to find and show, in screenshots at the
     narrow cells, in both languages. Examples: the panel's top follows the
     region's bottom, or the region stands above the panel across the
     column. The architect accepts it from that report.
   - The panel still does not close when a message arrives. Arranging is
     what the person is doing.

2. **"Announced" is an attribute today, not a measured event.**
   - The failed and unconfirmed saves are spans with `aria-live="assertive"`
     that are **inserted already filled**. That is the pattern RFC-071 found
     unreliable for the structure notice. It was the same in the status bar,
     so it is not new. But §5.4.8 says these messages are announced, and no
     test has heard one.
   - The region is in each pane, so changing the view (overview ↔ section)
     inserts it again, with whatever waits in it.
   - **Measure, then build:** for each of the four kinds, arriving, and for a
     view change while it stands, record the events the engine sends to
     assistive technology:
     - WebKitGTK: AT-SPI `object:children-changed`, `object:text-changed`,
       `object:announcement`, and the live-region attributes;
     - WebView2: UIA `LiveRegionChanged` and notification events, in the
       Windows check.
   - **Rule:** each message is announced once, when it arrives, and not again
     when the view changes. It is announced by the form the measurement
     shows the engines announce: a live region that is always there, or
     `role="alert"` rows. If that needs the region to be one element across
     views, it becomes one.
   - Tests hold the event, and are red on today's build wherever today's
     form is not announced.

**PR 4** (offering 175 % and 200 %) follows PR 3b.

### 15.11 PR 3b accepted; PR 3c: a message spoken on Linux, from outside the page (2026-12-31; review 170)

**PR 3b is accepted:** `6f93ae2` to `efe40bf`.

- **A message is never covered.** The panel's top follows the region's
  bottom (`message_room.js` sets `--message-room`). The panel's Close is never
  covered, and the Writing Area does not move.
  - The layout check reads 444 points in 48 cells by `elementFromPoint`.
  - 16 pictures. GUI and Windows checks, both red on today's build.
- **Each message is announced once, when it arrives, and not again when the
  view changes.**
  - An announcer outside every pane holds an always-present `role="alert"`
    and `role="status"`. Each arrival adds one `<p>`, removed with its message
    or after 10 s.
  - The visible rows are no longer live.
  - The announcer is accepted, over `role="alert"` rows: rows come and go
    with the view, so they would be announced again.
- **Measured on Windows (UI Automation):**
  - today, the failed save sends nothing (RFC-071's finding, confirmed), and
    a settings notice repeats on each view change;
  - now, one `LiveRegionChanged` on arrival, and nothing on a view change.
- 20 mutations plus two GUI mutants, all caught (three after their mutations
  were corrected). CI green (`52900392993`). Windows `52896718582`: new 7 of 7,
  today red.
- `files_with` sorts (`efe40bf`): a test flake that was already in the tree,
  found and fixed.

**The Linux finding.** WebKitGTK 2.54.6 sends no `object:text-changed` and no
`object:announcement` for **any** of eleven ways a page can put words into a
live region. Orca 51.2 speaks a live message only on those events. A real
Orca in the private session spoke none of them.
- **On Linux, a screen-reader user is not told that a save failed.**
  `known-limitations.md` now says so truly.
- §5.4.8 says these messages are announced. On Linux that is not yet true.

**Not chosen: moving focus to the message.**
- It takes the reader out of their text.
- Worse, the next Space or Enter they type would press Save As or Dismiss.
- A message must never capture keys typed for the text.

**PR 3c: speak from outside the page. Investigate first, then build.**
The page cannot make WebKitGTK speak, but the application owns the GTK
window around it. at-spi2-core defines `object:announcement`, and Orca
presents it.
1. **Can the shell send one?** Find whether this ATK / at-spi2-core provides a
   way for an application to raise an announcement on its own accessible
   (for example the window's `AtkObject`): ATK's notification signal, or the
   bridge's mapping of it. Check the versions it needs, and what the Flatpak
   runtime and the supported distributions ship.
2. **Does Orca speak it?** Measure with a real Orca in the private session,
   with speech captured to a file as in PR 3b (never to the speakers).
   Check the priority (polite or assertive) and that it is said once.
3. **If 1 and 2 hold, build it:**
   - On Linux, each arrival raises one announcement from the shell. It gets
     the same words and the same once-only rule as the page's announcer,
     which stays for Windows.
   - Neither speaks twice: on Linux the page's announcer is silent by the
     engine's own limit, which a test notes. If a later WebKitGTK starts
     speaking it, the test fails and the choice is made again.
   - Linux GUI: Orca's captured speech holds the failed save's words once,
     and nothing on a view change. Red on today's build.
   - `known-limitations.md` is corrected.
4. **If 1 or 2 does not hold:** report, and the limitation stands, said
   plainly.

**Optional for the owner:** WebKitGTK's silence is an upstream defect (no AT-SPI
event for live-region text). A report with the eleven-form probe can be
drafted, as for GTK's crash. Filing stays the owner's choice.

### 15.12 PR 3c accepted; PR 3d: said when it can be heard (2026-12-31; review 171)

**PR 3c is accepted:** `c89231c`, `aabe630`, `bee45a7`.
- **On Linux each message is said once, when it arrives, from the window's own
  accessible object.** It is ATK's `notification` (ATK 2.50, with the
  politeness), or the older `announcement` (2.46, words only), or nothing.
  The signal is looked up before it is emitted.
- at-spi2-atk turns it into `object:announcement`, and a real Orca 51.2 says
  it once, assertive or polite.
- The page's announcer stays, for Windows.
- Focus never moves.
- **Measured in omriss with a real Orca, its speech captured to a file**
  (`scripts/gui/silent-orca.sh`, `SILENT proven` on every run, by watching
  the owner's own audio server). Each of the four kinds is said once, with
  the right politeness, and nothing on a view change. Every arrival rule is
  red on today's build.
- 10 mutations are caught at Level 2. Two GUI mutants are caught. G3 is
  caught at Level 2 only, and the report explains why.
- **`gtk` 0.18 is a direct dependency on Linux.** It was already in the tree
  through `tao`; `Cargo.lock` changes by one line.
- **The GNOME 51 runtime** (RFC-074) has the signal and the bridge's
  listener, read from its files. Distributions older than at-spi2-core 2.50
  fall back or say nothing, and `known-limitations.md` says which.

**Found in review: a message must be said when the person can hear it.**
- Orca presents announcements only from the active application.
- A settings notice arrives at start-up, before the window has first been
  active. It was heard in the test only because Orca ran first and the
  window took focus at once.
- In the same way, a message that arrives while the person is in another
  application is said to no one, and never again.

**Rule:** a message that arrives while the window is not active is said once,
when the window next becomes active, if it still stands. A message that is
said while the window is active is never said again. One rule covers both the
start-up case and the away case.

**PR 3d:**
- the rule above, with the window's activation taken from the shell, which
  owns the window;
- Level 2: arrival while inactive, then activation, said once; dismissed
  before activation, said never; arrival while active, said once and not
  again on the next activation;
- Linux GUI with the silent Orca: a settings notice at start-up with another
  window active first, said once when omriss is activated. Red on PR 3c;
- the failed-save case once in Japanese: the words reach Orca's speech file
  in the interface language;
- a mutation for each.

**Disclosed by the dev team:** PR 3b's first Orca run was not made silent.
Orca could have spoken "Screen reader on." and a window title through the
owner's speakers. The stack is now proven silent on every run, and the 11-form
measurement was repeated under it, with the same result.

### 15.13 PR 3d: its premise was wrong, and it is withdrawn; PR 4 starts with a list (2026-12-31; review 172)

**§15.12's reason was false.** It said Orca presents announcements only from
the active application. The dev team built the rule as ordered, then measured
the reason:
- PR 3c's own build, with another window active: the failed save was raised
  at once, and Orca said it at once;
- a bare GTK window that is not active: Orca said all four announcements;
- Orca 51.2's source: the "not from the active application" test applies to
  `children-changed`, and `object:announcement` has none.

So on the reader we can measure, PR 3c already told a person who was in
another window, and PR 3d would hold the message back until they return.
That is a delay with no gain. **The rule is withdrawn.** Holding a message
back for a screen reader we cannot measure would be guessing, and the person
we can measure would pay for the guess. The architect's error is recorded
here, with the dev team's measurement that found it.

**PR 3e:**
- revert the rule and its wiring (`56944a1`, `6271528`): `tell`, the
  `active` prop, `use_window_active`, and their tests and mutations;
- **keep the Japanese failed-save GUI case.** It is true on PR 3c, and it is
  the only place the words reach Orca in the interface's other language;
- keep the harness note: Orca's one-instance check is user-wide;
- the docs say what PR 3c does;
- the result must be PR 3c's behavior exactly, plus the `ja` case: the
  `regress-speak.sh` cases of PR 3c pass, and `ja` passes.

**What remains true and is recorded:**
- A person whose screen reader is not running when a message arrives does
  not hear it later. The message stands in the page, and Tab and F6 reach
  its buttons.
- A screen reader that does ignore inactive applications is not measured.

**PR 4, offering 175 % and 200 % (§15.1 item 5), begins with a list, not a
change.** The held-back counts are 80 findings at 175 % and 170 at 200 %, in
the whole matrix. §15's investigation also found findings at **125 % and 150
% in 540×360**, and those sizes are offered today. 540×360 is the default
window under Windows' own text size at 200 % (§10), and with omriss's 200 % it
is four times the normal size.

Before the criterion for offering is applied, the dev team lists every
finding in the whole matrix, at **every** size:
- by view, window, language and kind;
- with its cause;
- with what would remove it.

The architect then decides two things together, from that list:
- what to fix;
- whether §15.1 item 5's bar (0 findings in all four windows) is the right
  one, or whether it should be the bar the offered sizes are held to today
  (§11.1.1: the default windows). That rule must be the same for every size
  offered.

### 15.14 PR 3e accepted; the list; PR 4 decided (2027-01-01; review 173)

**PR 3e is accepted:** `556568e`. `git diff bee45a7 -- crates` is empty at
`556568e`, so this is PR 3c's behavior exactly. The `ja` case passes, the
docs say what PR 3c does, and the measurement of §15.13 stays as a tool.

**The list** (`084a715`, an ignored measurement) covers every finding in the
whole matrix at every size, 252 in all:

| size | findings |
|---|---|
| 100 % | 0 |
| 125 % | 0 |
| 150 % | 2 |
| 175 % | 80 |
| 200 % | 170 |

- 1080×720 and 864×576 have none at any size. All but 2 are at 540×360.
- **150 %, offered today, has 2.**
- Every finding has one of six causes, A–F:

  | | what | where |
  |---|---|---|
  | A | a dialog's `min-width: 20rem` wider than the window | 175 %, 200 % |
  | B | the status bar's file name, which cannot shrink | 200 % |
  | C | a disabled Quick Actions row whose reason is squeezed | 175 %, 200 % |
  | D | the Settings "Reset settings?" row, which cannot wrap | from 150 % |
  | E | the Line spacing rows, which cannot wrap | 200 %, hidden behind A |
  | F | the section-title field's value, 2 px wider than the field | 200 %, 540×360 |

- With A–E applied in a scratch tree and taken out again, every size from
  100 % to 175 % has 0, and 200 % has 1 (F).

**Decided: the bar.** It is the stricter one, §15.1 item 5: **0 findings in
the whole matrix, all four windows, for every size offered.**
- It is reachable: A–E are ordinary robustness that removes failure modes in
  small windows for everyone, not special cases for large sizes.
- One bar for every size means 150 % is held to it too, so D is fixed for
  150 % as much as for 200 %.
- The lesser bar (§11.1.1, the default windows only) would have offered
  200 % with D alone and left 168 findings in the window that Windows' own
  200 % text gives. That is the person this item is for.

**Decided: what to fix.**
- **A:** a dialog's floor cannot exceed the window:
  `min-width: min(20rem, calc(100vw - 2rem))`.
- **B:** the file name shrinks and ends in an ellipsis, with the whole path
  in its title, as the breadcrumb does (§15.1 item 6).
- **C:** a Quick Actions row wraps rather than squeezing its reason. Its
  reason is what tells a person why a command is disabled, and it must be
  read whole.
- **D:** the "Reset settings?" row wraps, and its button never shrinks below
  its word.
- **E:** a Line spacing row wraps, so its sample text keeps room to be read.
- **F is the check's rule, made true, not loosened.** A one-line field holds
  the person's text and scrolls it, which is how every field works. A value
  longer than its field is not a fault. A **placeholder**, a label or a
  button that is cut is a fault, because it cannot be scrolled to.
  - `measure.js` excuses a field's value, and only its value.
  - A test holds that a cut placeholder is still a finding, and that a
    value longer than its field is not.

**PR 4:**
1. **The CSS for A–E, and F's rule** with its two tests. Red proofs: the
   list's cells for each.
2. **175 % and 200 % are offered.**
   - `TextSize::OFFERED` gains them, with their words in Settings in both
     languages.
   - `markup_in`'s rewrite of the gate goes.
   - The held-back test becomes "every offered size has 0 findings in the
     whole matrix". No size is held back any more.
3. **The engines:**
   - **Windows:** the `fit` and `widepage` items run at every offered size in
     WebView2, and "the page is as wide as the window" becomes a gate
     (§15.6 decision 4).
   - **Linux GUI:** at 200 % in a 540-px window, Settings and Quick Actions
     open inside the window, read by AT-SPI extents.
4. **Docs:**
   - `known-limitations.md`: the text-size section corrected, including the
     two sentences §15 did not reproduce;
   - the user guide: the panel, the toolbar's buttons in Quick Actions, and
     the sizes (RFC §8).
5. A mutation for each rule, from clean builds.

When PR 4 is accepted, RFC-080's 0.20.0 item is complete, and RFC-081 §3.3a
(the toolbar's overflow) with it.

### 15.15 PR 4 reviewed: not yet accepted; PR 4b (2027-01-02; review 174)

**Accepted as built:**
- **The CSS for A–E.** B keeps the directory giving way first, which is
  RFC-088 §11's order.
- **F's rule.** A field's value is excused, and only its value. A cut
  placeholder is measured as drawn, because Chromium's `scrollWidth` does not
  include it.
- **The whole-matrix test, and the style-sheet test** that holds D's two
  halves, which the matrix cannot see one at a time.
- **The docs.**
- **`check-layout.sh`:** 37 passed. `ci.yml` is green on `0cf0024` (run
  53065406014).

**Not accepted yet, because Windows was not measured.** GitHub ran no job
when the dev team dispatched. The architect dispatched `windows-checks.yml`
on 2027-01-02 on three builds:

| build | result |
|---|---|
| PR 4 (`0cf0024`) | red: `fit`, `textsize`, `colors`, `mapdrop` |
| PR 4's scripts on `cafc547` (the red proof) | the size fault is caught at 175 and 200 % in `fit` and `widepage`, as designed |
| **`main` at `cafc547`** | **red: `mapdrop`** |

- **`mapdrop` is red on `main`.** The drop inside a section's own child is
  refused, but the status line shows the file's path, not the reason. The
  last full Windows run was 2026-12-21, so this came in with 0.20.0's work
  and was never seen. **It is a tag blocker:** `release.yml` runs these
  checks.
- **`colors` is red on PR 4 only.** The check chooses dark-high and the page
  stays on "computer". It passed with PR 4's scripts on `cafc547`, so PR 4's
  product is suspected until it is shown otherwise.
- **`fit` and `textsize` fail because of the check's own mistakes:**
  - `fit`'s `notice` view writes a damaged settings file, which loses
    `text_size`;
  - at 150 % and above, the runner's 1008-px window is narrower than
    44.25 rem, so the Map is a closed panel and `fit` cannot find a row's
    menu;
  - `textsize` still counts three sizes in one place.

**Found in review: the size names do not rank.** The names are
"Extra large" (150 %) and "Very large" (175 %), and とても大きい and
さらに大きい. Neither pair says which is larger, so the words mislead.
**Decided:** comparative words, each step larger than the last:

| % | en | ja |
|---|---|---|
| 100 | Normal | 標準 |
| 125 | Large | 大きい |
| 150 | Larger | より大きい |
| 175 | Even larger | さらに大きい |
| 200 | Largest | 最大 |

150 %'s name changes from 0.19.0. The percent is shown beside each name, so
a person who knows a size by its number still finds it.

**PR 4b:**
1. **`mapdrop` on `main`:** find the commit that made it red, and fix the
   product or the check. If a refusal's reason is said nowhere, that is a
   product fault (RFC-092 §8).
2. **`colors`:** find the cause and fix it.
3. **`fit` and `textsize`:**
   - the `notice` view keeps its size;
   - a narrow window opens the Map panel before it reads a row;
   - five sizes.
4. **The size names** above, in code, tests, GUI scripts and docs.
5. **A full `windows-checks.yml` run on the head, green.** Also the red proof
   with `binary-ref` as a **full** commit id; a short id cannot be fetched.
   From now on, every report whose change touches the product or
   `checks.ps1` includes a full Windows run, not only `-Items`.
