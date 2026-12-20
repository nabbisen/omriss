# RFC-081: Keyboard Compatibility and the Quick Actions Utility

**Project:** omriss — Omriss Editor
**Milestone:** M16 — Readable and operable (0.19.0)
**Status.** Proposed
**Document type:** Detailed RFC design
**Primary audience:** Architect, Rust developer, UI/UX designer, QA engineer
**Depends on:** RFC-022, RFC-059 (§12, landed)
**Related RFCs:** RFC-014, RFC-028, RFC-053, RFC-080, RFC-082, RFC-083

---

## 1. Summary

1. Shortcuts follow **the letter printed on the key**, on every keyboard
   layout.
2. **One binding table** declares each command's keys; the interpreter,
   Quick Actions and the keyboard reference page all derive from it.
3. **Quick Actions becomes the help utility**: one place to find every
   action, what it does, whether it can run now, and its keys — including the
   keys that work where the user is.
4. **New keys are chosen by a study**, never on instinct.
5. RFC-059's open sections §6.1, §6.3 and §6.5 are carried here.

Approved by the owner on 2026-11-26 (plan:
`.git-exclude/specs/omriss-plan-accessibility-keyboard-rtl-draft.md`).

## 2. Findings (2026-11-26)

| Finding | Where |
|---|---|
| **Shortcuts match physical key positions** (`Code::KeyZ`, …). On German QWERTZ, Z and Y swap: **the key labelled Z performs Redo**. On French AZERTY several shortcuts land on other letters | `crates/app/src/input/keyboard.rs:65-79` |
| Shortcut labels are hand-typed strings in the registry, separate from the mapping; they can drift, and macOS is told "Ctrl" where Cmd is used | `crates/ui/src/interface/commands.rs` |
| Quick Actions lists commands by title only; hints are 11px; contextual keys (Esc, Enter, arrows, Tab) appear nowhere in the app | `crates/components/src/command_palette.rs` |
| The full key list exists only in the online book | `docs/src/keyboard-reference.md` |
| RFC-059 §6.1 (toolbar reachable only by many Tabs), §6.3 (undo with a pending draft), §6.5 (no direct move to the Document Map or Writing Area); the Document Map's keys handled twice (RFC-059 §12) | RFC-059 |
| Ctrl+\` works on a Japanese JIS keyboard — checked by the owner, 2026-11-26 | — |

## 3. Design

### 3.1 Letters by what is printed on the key

A letter shortcut matches `KeyboardEvent.key` when that is a Latin letter, and
falls back to the physical `code` otherwise: an Arabic, Cyrillic or Greek
layout produces non-Latin letters, and there the key's position is the only
sensible match. Non-letter keys (arrows, Enter, Esc, F-keys, punctuation) are
decided case by case in the study (§3.5), because punctuation moves between
layouts.

### 3.2 One binding table

Each command declares its keys once, as data. From that table:

- the interpreter is generated (`keyboard::interpret` stops being hand-written
  matches);
- Quick Actions shows the keys;
- the keyboard reference page is checked against it by a test, so the book
  cannot drift;
- labels are platform-aware (⌘ on macOS) and translated where they contain
  words ("Esc", "Enter").

### 3.3 Quick Actions as the help utility

One place, rather than a palette and a separate help dialog that could
disagree:

- **every** action is a command — an audit makes the registry complete
  (toolbar, menus, the entry point of every dialog);
- each entry shows its title, **a one-line description**, and its keys at a
  readable size (RFC-080 §5.4);
- an action that cannot run now is **shown disabled with the reason** the
  user can act on ("Save — no document is open"), never silently absent
  (RFC-053's rule);
- search matches titles, descriptions and keys (typing "ctrl+s" finds Save);
- with an empty query, entries are grouped by area, and a **"Keys here"**
  section lists the keys that work where focus was — Document Map arrows,
  Enter, Esc, Tab — styled and announced as information, not as actions;
- its own keys are stated in a visible footer.

### 3.3a Finding Quick Actions and the keys — visible and hidden

*Added 2026-11-26 on the owner's finding: Ctrl+P opens Quick Actions, and
nothing in the visible app says so — the welcome screen, the toolbar and the
status bar never mention it.*

A help utility nobody can find is not help [COGA 4.3.4, 4.8.5]. What is
visible and what waits is decided by one question: **does a user who knows
nothing need it to get started?**

**Always visible**

| What | Where | Why |
|---|---|---|
| A **Quick Actions button**, word and icon | the toolbar, at a fixed place beside Settings | it is the door to every action and to the keys; a door must be visible. When the toolbar runs out of room (large text, narrow window), other buttons move into Quick Actions first — **this one is the last to go** |
| Its key, in words | the welcome screen's start line ("…or press Ctrl+P to find any action"), and the Quick Actions footer | the one key worth learning, shown where a new user looks first |
| Each command's keys | beside the command, inside Quick Actions | the place a user goes to find an action is the place to learn its key |

**One step away — hidden until asked for**

| What | How it is reached | Why not visible |
|---|---|---|
| **"Keys here"** — the keys that work where the user is | Quick Actions with an empty search (§3.3) | useful once the user wants to go faster, noise before |
| **All keyboard shortcuts**, grouped by area | a Quick Actions command | a reference, not a starting point |

**Not added**

- **Key hints on every toolbar button.** They would change today's look for
  everyone (RFC-080 §4 rule 3) and crowd the toolbar at large sizes. Instead,
  every control with a key carries **`aria-keyshortcuts`** from the binding
  table, so screen readers announce the key without anyone seeing clutter.
- **A Quick Actions entry inside Settings.** Settings is where settings are
  (RFC-083); a door hidden inside a dialog is not a door. The toolbar button
  is always visible, which Settings is not.
- **Tooltips as the only place a key is written** — hover is not for
  essential information (RFC-080 §5.4 rule 3).

The button's label is part of RFC-080's vocabulary audit (§5.4 rule 10):
"Quick Actions" is this application's own term, and the audit decides whether
a plainer word ("All actions") serves first-time users better, in both
languages.

### 3.4 Moving between areas — RFC-059 §6.1 and §6.5

Commands "Go to toolbar", "Go to Document Map" (the active node, not the
container), "Go to Writing Area", always in Quick Actions. Whether a key
cycles between areas — and which — is decided by the study.

### 3.5 The key study

Before any new key is assigned, this RFC records for each candidate:

- **platform conventions** — Windows, GNOME, KDE, macOS. GNOME's, for
  instance: Ctrl with a letter; Shift+Ctrl for the reverse of a function; no
  Alt+letter shortcuts, which collide with access keys; Esc closes transient
  containers; "don't assign shortcuts for everything" [GNOME];
- **what the WebViews already do** with it — WebView2 and WebKitGTK built-in
  keys (zoom, print, reload, find, developer tools);
- **input methods**, Japanese first;
- **screen readers** — NVDA, JAWS, Narrator, Orca, and the keys they reserve;
- **layouts** — QWERTY, QWERTZ, AZERTY, JIS, Arabic;
- **reach** — laptops where F-keys need Fn; one-handed use; **Sticky Keys**,
  which older users rely on: every chord must work with modifiers pressed in
  sequence.

Rules:

- **A shortcut is only an accelerator.** Every action is reachable without
  one — Quick Actions and visible controls.
- **Fewer is better.** Only frequent actions get keys.
- **Existing keys change only for a measured reason**, with a note to users:
  changing what a key does is the most confusing change an app can make. The
  study covers existing keys too (Ctrl+P is Print by convention on every
  platform, for example).

Candidates evaluated, none decided: help (opening Quick Actions at "Keys
here"), text size, moving between areas, settings. Measurements: dev team on
Linux; owner on Windows and JIS.

### 3.6 RFC-059's remainder

- **§6.3, undo with a pending draft: settled in 0.18.0** (release section
  E.1, `act_on_history`). Typing not yet applied is applied as one step and
  that step is undone; redo brings it back; nothing is discarded; the keys and
  the toolbar take the same path. What remains here is only to **state** the
  contract where the user looks: the keyboard reference and "Keys here".
- **The Document Map's double-handled keys:** a key the tree handles does not
  also reach the application's shortcuts.

## 4. Non-goals

- User-customisable shortcuts. The binding table makes them possible later
  without a redesign.
- Access keys (Alt+letter mnemonics) — a study candidate only.

## 5. Validation

- Unit tests over the binding table: each layout's key events (QWERTY,
  QWERTZ, AZERTY, JIS, Arabic) resolve to the intended command.
- The reference-page agreement test.
- Quick Actions: level-2 tests for descriptions, disabled reasons and "Keys
  here" per area; GUI check with `scripts/gui/`.
- Sticky Keys: every shortcut with sequential modifiers — owner on Windows,
  dev team on GNOME.
- The study's table, with each row's evidence.

## 6. Acceptance criteria

- On QWERTZ and AZERTY, the key labelled Z undoes.
- No hand-written shortcut label remains.
- Every action can be found and run from Quick Actions; every disabled entry
  says why.
- Every key assignment has a row in the study with its reasons.
- RFC-059 §6.1, §6.3 and §6.5 are each resolved or explicitly deferred here.

## 7. Sources

[GNOME] GNOME Human Interface Guidelines, *Keyboard* (read 2026-11-26).
Others as listed in RFC-080 §9.

## Found during the 0.18.0 release (2026-12-04)

- **Quick Actions lists commands that do nothing:** Back, Forward, the parent
  command, and the command that opens Quick Actions. 0.18.0 section E wired
  Undo and Redo, which had the same gap. RFC-081 wires the rest, and adds a
  guard that **every listed command has a handler**, so a listed command can
  never be dead.
- From RFC-087 §10: after Up or Down on an overview card, focus stays on the
  first card while the highlight moves, and Space on a card does nothing.

## 8. First slice: 0.19.0 item 5 (designed 2026-12-04)

§3.1, §3.2 and the dead commands, built before the study (item 11) so that
the study's keys land in a table rather than in hand-written matches.
**No key is added, removed or moved in this slice.**

**Why commands go dead today:** there are two dispatchers.
- Keys become an `AppCommand` and go through `dispatch_command`.
- Quick Actions sends a string id to `dispatch_palette`, whose last arm is
  `_ => {}`.

So Back, Forward and "Up one level" have handlers for their keys, but
nothing for their Quick Actions entries. The string ids and the labels are a
third copy of the same facts.

1. **One command type.** Every action is one variant of a `Command` enum in
   `omriss-ui`. The registry (title, description later, binding, whether
   Quick Actions lists it) is keyed by it. String ids leave the dispatch
   path.
2. **One dispatcher,** `dispatch(Command)`. Keys, Quick Actions and the
   toolbar all reach it. Its `match` has **no wildcard and no empty arm**,
   so a new variant without a handler does not compile. A source test
   forbids `_ =>` in it.
3. **Context keys stay contextual.** Esc, Enter and the arrows resolve to
   commands only where they act today. "Up one level" is a listed command;
   its key is Esc where Esc does that.
4. **Quick Actions does not list itself.** Choosing "Quick Actions" inside
   Quick Actions can do nothing useful. Its key stays in the table, and the
   footer states it (item 11).
5. **The binding table is data:** a command, a key and modifiers.
   - A key is either a **letter** or a **named key**.
   - **A letter matches `KeyboardEvent.key`, compared without case, when that
     is one Latin letter. Otherwise it matches the physical code** (§3.1).
     Named keys and punctuation keep matching the physical code until the
     study decides them.
6. **The modifiers work exactly as today.** Ctrl or Meta counts as the
   primary modifier on every platform. **Only the label changes:** on macOS
   it shows ⌘, because ⌘ is what works there. Which modifiers *should*
   count is the study's question.
7. **Shortcuts do not fire during input-method composition.** Today the
   Rust interpreter does not check it: only `focus.rs` does. A Japanese
   user's Enter or Ctrl+Z belongs to the input method while it composes.
8. **Labels are derived** from the table and the platform. No hand-written
   shortcut string remains (§6).
9. **The keyboard reference cannot drift.** A test checks each key row of
   `docs/src/keyboard-reference.md` against the table: keys and commands,
   not wording, which RFC-080's vocabulary audit owns.

## 9. First slice reviewed: round 2 (2026-12-08)

Commit `a995899` was reviewed and is **not yet accepted**. No key that worked stops working, none fires
twice, and the old binary fails German and French on Windows while this one passes. These decisions and
fixes come first.

1. **A key that prints a punctuation mark or a digit has no letter binding.** §8.5 is narrowed: a single
   ASCII letter matches by the key; a single ASCII non-letter matches no letter; anything else (a
   non-Latin letter, or a named value such as `Process`) falls back to the physical code.
   - Today Ctrl+; undoes on Dvorak and opens Quick Actions on Colemak and Workman: bindings no one chose.
2. **Search opens and focuses the search field. It never closes.** This holds for Ctrl+F and Quick Actions
   alike; Esc (`CloseSearch`) closes. Choosing "Search" and having the panel disappear misleads. The
   keyboard reference and the CHANGELOG say so.
3. **No text field acts on an input method's Enter or Esc.**
   - Today the section-title dialog (`split_dialog.rs`) submits or cancels on the Enter or Esc that
     confirms a conversion, which is the everyday Japanese case.
   - Every handler that acts on Enter or Esc in a field asks the one composition guard. A source test
     finds any `Code::Enter` or `Code::Escape` match without it.
4. **A listed command that cannot act says why.**
   - "Up one level" from Quick Actions in the plain file text leaves it, as Esc does.
   - In the overview, the status line says there is no level above.
5. **The keys that run a command keep them from the WebView.** First the Windows runner measures whether
   Ctrl+F and Ctrl+P open WebView2's find bar or print dialog. If they do, every chord that runs a command
   prevents its default.
6. **Checks that cannot pass by testing nothing:**
   - The Windows layouts step: `record` only when the window's layout cannot be confirmed. A confirmed
     layout whose page sees another key is FAIL. Both the undo and the redo keys are checked as seen.
     The US case must pass, or the step fails.
   - `regress-commands.sh`: each negative check comes after a positive one that proves the app is there
     and readable.
   - The empty-arm source test ignores whitespace (`=> { }`, `=> {\n}`).
7. **Recorded, not built now** (study, item 11):
   - macOS's Enter after `compositionend` with `isComposing` false (a page-side guard would be needed);
   - ⌘+` being the system's window switch;
   - Korean: the first Ctrl+S or Ctrl+Z while a syllable is composing is the input method's (by §8.7).
     `known-limitations.md` says this one.
8. **Kept as built:**
   - Back and Forward from the toolbar resync and prune;
   - the unreachable Esc branch is gone;
   - five commands are unlisted;
   - no JIS step is given to the owner;
   - the `keyboard-types` dependency of `omriss-ui`.

Handoff: `rfcs/handoffs/081-keyboard-compatibility-and-quick-actions-utility/task-breakdown-pr-plan.md` ("Round 2").

## 10. First slice accepted (2026-12-08)

**Round 2 is accepted** (`0705597`, `17d4243`).
- A punctuation key binds no letter.
- Search only opens and focuses.
- One composition guard serves every Enter and Esc in a field, and a source test finds any handler without it.
- "Up one level" leaves the plain file text, or says why it cannot.
- The layouts step fails on a confirmed layout whose page sees another key. Red proofs: German, run
  `47944610571`; the US control, run `47948621443`.
- The layout is confirmed on the window that takes the keys (`Chrome_RenderWidgetHostHWND`), because the
  top-level window's layout lags one switch behind.

**§9.5, decided: nothing is prevented.** On `windows-latest`, Ctrl+F and Ctrl+P open no find bar and no
print dialog, and no new window. Each opens omriss's own Search or Quick Actions. A default that does nothing
is not taken away. If a later WebView2 shows one, the Windows step `keydefaults` sees the new window and fails.

## 11. The rest: 0.19.0 item 11 (designed 2026-12-19)

§3.3–§3.6 hold. The first slice (§8–§10) built the table that this section's keys land in. This section
rules on what §3–§5 left open, and orders the work.

### 11.1 Rulings

1. **Nothing is given to the owner to measure** (owner, 2026-12-05). §3.5's "owner on Windows and JIS"
   and §5's "Sticky Keys — owner on Windows" are withdrawn:
   - **Windows layouts, JIS included,** are measured by the Windows checks, with the layout installed and
     confirmed on the window that takes the keys, as §10 did for German. The owner's 2026-11-26 Ctrl+`
     check on a physical JIS keyboard stays recorded as a data point.
   - **Sticky Keys** is turned on by the Windows checks (`SPI_SETSTICKYKEYS`), and every shortcut is sent
     with its modifiers pressed in sequence. On GNOME it is the same with `slowkeys`/`stickykeys` on a
     private session.
   - **Screen readers' reserved keys** (NVDA, JAWS, Narrator, Orca) are read from their own key lists, with
     the source and its date in the study's row. They are not measured, because a key a reader takes never
     reaches omriss.
2. **The study is a table in this RFC**, §11.3, filled by PR 1 before any key is assigned. Each candidate
   row has its evidence for each of §3.5's six questions, and the decision with its reason. **"No key"
   is a valid decision**, and the default (§3.5: fewer is better).
3. **The candidates:**
   - help (Quick Actions opened at "Keys here");
   - text size (larger, smaller, as at start);
   - moving between areas (§3.4);
   - show and hide the Document Map (RFC-087);
   - Settings.

   **Existing keys** are rows too: Ctrl+P (Print by convention), Ctrl+Shift+P, and Ctrl+` (a dead key on
   several layouts). They change only for a measured reason, with a CHANGELOG note to users (§3.5).
4. **"Go to Document Map" shows a hidden map**, then puts focus on the active row (RFC-087 §2). It does
   not hide it again. "Go to Writing Area" and "Go to toolbar" are listed always, and work from anywhere,
   dialogs excepted.
5. **Quick Actions' name** stays "Quick Actions" in this item. RFC-080's vocabulary audit (item 10,
   PR 5) decides whether a plainer word serves better. A rename is a catalog change only, because every
   place derives the name from one key.
6. **Disabled entries say why, in a sentence the user can act on.** The reason comes from the same check
   that refuses the command, so the two cannot disagree. For the Map's row operations it is
   `menu_capabilities` (RFC-090), whose reasons the row menu already shows. A test runs every command in
   every state and checks: enabled ⇔ it would act, and every disabled one has its reason.
7. **"Keys here" is information, not actions**: a list under a heading, announced as a list, with no
   option role. Its contents come from the area focus was in before Quick Actions opened. It includes the
   contract of Undo with typing not yet applied (§3.6, RFC-059 §6.3).
8. **The Map's double-handled keys** (§3.6): a key the tree handles stops there, by one rule in one
   place. A test sends each tree key and checks that no application command also ran.
9. **The overview** (RFC-087 §10): after Up or Down, focus moves with the highlight. Space on a card does
   what Enter does, as on a button.
10. **The keyboard reference page** gains "Keys here" for each area, the Undo contract, and every key
    the study adds. The agreement test (§8.9) holds it to the table.

### 11.2 Order: one PR each

| PR | What | RFC |
|---|---|---|
| 1 | The key study, §11.3's table filled, with the Windows layouts and Sticky Keys measured. No key changes | §3.5, 11.1.1–3 |
| 2 | Quick Actions as the help utility: descriptions, disabled with reasons, search by keys, "Keys here", its footer; the button with its word in the toolbar; the welcome line; `aria-keyshortcuts` from the table; "All keyboard shortcuts" | §3.3, §3.3a, 11.1.5–7 |
| 3 | Moving between areas, "Go to Document Map" showing a hidden map, the keys the study decided, the Map's double-handled keys, the overview's focus and Space | §3.4, §3.6, RFC-087, 11.1.4, 8, 9 |

PR 2 and PR 3 add their words in both languages, and add to the layout check (Quick Actions with
"Keys here" in each area, at both window sizes). The Windows checks run each PR's keys on the layouts
of §3.5, with a red proof on the build before. **When PR 3 is accepted, RFC-087 moves to `done/`** (its
layout check over the hidden map is RFC-079's, already in).

### 11.3 The key study (filled 2026-12-19, PR 1)

Sixteen chords: the five candidates' (§11.1.3) and the three existing keys. The columns are §3.5's six
questions. **Decision** is left to the architect; the text after "Dev team:" is a recommendation with its
reason, and **"no key" is the default** (§3.5). No key was changed by this PR.

How each column was measured is in §11.3.1. In the table, "page" means what the page is told of the key
(`key`, `code`, modifiers), the only thing omriss can act on. `C` is Ctrl, `S` is Shift.

| Candidate | Conventions | WebViews | Input methods | Screen readers | Layouts | Reach, Sticky Keys | Decision |
|---|---|---|---|---|---|---|---|
| **Help: F1** | Help on Windows and GNOME; macOS only Control-F1 | WebView2 and WebKitGTK: nothing happens; no help window | Idle: reaches the page. Composing: Windows page sees `Process` then `F1` flagged composing; Linux Mozc takes it | JAWS: Insert+F1 only; Narrator: with its key only; NVDA, Orca free | Same on all five | An F-key: needs Fn on many laptops (KDE HIG). No modifier | Open. Dev team: **yes**, as Quick Actions at "Keys here". The toolbar button stays the way for those without Fn |
| **Help: Ctrl+/** | None found (GNOME, Microsoft, KDE); macOS Command-/ unstated | Nothing | Composing: reaches the page flagged composing | Narrator: with its key only | Needs Shift on German (Ctrl+Shift+7), French (Ctrl+Shift+.) and Arabic (Ctrl+Shift+L's key); plain on US, JIS. `Shift` is matched exactly (`bindings.rs`), so the chord as written does not match on three layouts | Two modifiers on three layouts | Open. Dev team: **no** |
| **Help: Ctrl+?** | GNOME: "Ctrl+? opens the shortcuts dialog"; macOS Command-? opens Help | Nothing | Same as Ctrl+/ | Free on all four | Always Shift; the key is `Slash` (US, JIS), `Minus` (German), `KeyM` (French); **Arabic has no key that prints it** | Two modifiers, always | Open. Dev team: **no**: F1 covers help; no key on Arabic |
| **Text size: Ctrl+=** | Zoom in is Ctrl++ (GNOME, Microsoft, KDE); no page read names Ctrl+= | **Neither WebView zooms** (page width and device ratio unchanged on every layout) | Reaches the page, flagged composing | Free on all four | **German: it is Ctrl+Shift+0 and nothing reaches the page at all.** Plain on the others | | Open. Dev team: see the row for Ctrl+0 |
| **Text size: Ctrl++** | GNOME, Microsoft, KDE: Zoom In | Same | Same | Narrator: Ctrl+its key+Plus only | Reaches on all five: plain `+` on German, Ctrl+Shift+= elsewhere | Two modifiers except on German | Open. See Ctrl+0 |
| **Text size: Ctrl+-** | GNOME, Microsoft, KDE: Zoom Out | Same | Same | Narrator: Ctrl+its key+Minus only | Reaches on all five (the `6` key on French) | One modifier | Open. See Ctrl+0 |
| **Text size: Ctrl+0** | GNOME, Microsoft, KDE: normal size | Same | Same | Free on all four | **French: it is Ctrl+Shift+0 and nothing reaches the page.** Plain on the others | | Open. Dev team: **no keys for text size in 0.19.0**: the pair Ctrl+= and Ctrl+0 is lost on German and French, and a set without "back to normal" misleads. Size is a setting (RFC-080). If keys are wanted: Ctrl++ and Ctrl+- only, which reach on all five layouts |
| **Areas: F6** | Microsoft: "Go to the next UI pane", to be implemented by the app; macOS Control-F6; GNOME: not stated | Nothing | Idle: reaches the page. Composing: the IME takes it (Windows: `Process` only; Linux: nothing) | JAWS, NVDA, Orca: free; Narrator: with its key only | Same on all five | An F-key (Fn). No modifier | Open. Dev team: **yes** |
| **Areas: Shift+F6** | Microsoft: previous pane; macOS Control-Shift-F6 | Nothing | Idle: reaches the page. Composing: reaches it flagged composing | Same as F6 | Same on all five | One modifier | Open. Dev team: **yes**, with F6 |
| **Map: F9** | GNOME: F9 toggles the utility pane; Microsoft: F7, F8, F9, F12 for non-standard frequent commands | Nothing | Idle: reaches the page. Composing: the IME takes it (Windows: `Process` only) | JAWS: Insert+F9 only; NVDA: its key+F9 only; Narrator: with its key only | Same on all five | An F-key (Fn) | Open. Dev team: **yes** |
| **Map: Ctrl+\\** | None; Microsoft's guide names `\` among the characters not to use, as locale-specific | Nothing | Composing: reaches the page flagged composing | Narrator: with its key only | **German and French: AltGr+key; the page sees `\` with no modifier at all**, the same as typing a backslash. Plain on US, JIS, Arabic | Not usable on two layouts | Open. Dev team: **no** |
| **Map: Ctrl+B** | Bold in GNOME, Microsoft, KDE, macOS | Nothing | Composing: the IME takes it (Windows: `Process` only) | Free on all four | Plain on US, German, French, JIS; no Latin `b` on Arabic (the physical key is used, §3.1) | One modifier | Open. Dev team: **no**: it means Bold everywhere |
| **Settings: Ctrl+,** | GNOME: Preferences; macOS: Command-Comma; Microsoft: none | Nothing | Composing: reaches the page flagged composing | Narrator: with its key only | Reaches on all five. Needs Shift on Arabic (Ctrl+Shift+,), so a chord that rejects Shift fails there | One modifier (two on Arabic) | Open. Dev team: **yes**; the binding must not reject Shift for a punctuation key whose layout needs it |
| **Existing: Ctrl+P** | Print in every platform's guide | WebView2 does not print on Ctrl+P here (no dialog, no window) | Composing: the IME takes it (Windows: `Process` only); nothing fires | Narrator: legacy layout, with its key only | Reaches as `p KeyP C` on US, German, French, JIS; Arabic: physical key | One modifier | Open. Dev team: **keep**: no measured failure, so §3.5 gives no reason to change it |
| **Existing: Ctrl+Shift+P** | GNOME: Print Preview | Nothing | Composing: the IME takes it | Free on all four | Same as Ctrl+P | Two modifiers | Open. Dev team: **keep** |
| **Existing: Ctrl+`** | None; macOS Command-` switches windows | Nothing | **JIS, input method on, idle: nothing reaches the page** (Ctrl+Zenkaku/Hankaku is the IME's). Input method off: reaches as `Zenkaku` / `Hankaku`, code `Backquote` | Free on all four | **German: `Dead`, code `Equal`, Ctrl+Shift. French: `Dead`, code `Digit7`, no modifier (AltGr).** JIS: the key is Zenkaku/Hankaku. The binding matches by `code` where the printed key is a dead key (§3.1), so the physical key left of 1 on German and French works, and is never the one printing `` ` `` | | Open. Dev team: **keep** and say where the key is in the reference page; raw view stays reachable in Quick Actions. A replacement key is a new row, to be measured first |

**Sticky Keys is not measured.** The Windows runner does not latch an injected modifier: with Sticky Keys on
(`SPI_SETSTICKYKEYS`, confirmed by reading it back), one tap of Ctrl leaves the system without Ctrl held
(`GetKeyState` and `GetAsyncKeyState` both say not held), so the chords sent in sequence reached the page
without their modifiers. That says nothing about the real filter. It stays open. What is known: a chord of
one or two modifiers and a key is the same event stream to the page whether held or latched, *if* Windows
reports the latched modifier on the key event; **this has not been checked**. On GNOME, Sticky Keys is
mutter's, which XKB-set modifiers do not pass; also not measured.

#### 11.3.1 How each column was measured

- **Conventions**: the platforms' own pages, read 2026-12-19: GNOME HIG (keyboard, reference, utility panes,
  sidebars), Microsoft Learn (keyboard accelerators, 2026-08-28; keyboard accessibility, 2026-11-10; access
  keys, 2026-06-25; the Win32 keyboard guide, 2025-05-12, written for Windows 7), Apple HIG (keyboards,
  sidebars), KDE (only the legacy 4.14 KStandardShortcut page could be read; **KDE's current defaults are
  unverified**). "Not stated" means the page says nothing.
- **WebViews**: on Windows, WebView2 on `windows-latest`, each chord sent with `SendInput`; on Linux,
  WebKitGTK in a private session, by XTEST. After each chord: the page's width and device ratio (a zoom
  changes either), any new window, and the keydown events the page saw. **No chord zoomed, printed, opened a
  window or reloaded the page, on either platform.** Not tried: F5, Ctrl+F, Ctrl+Shift+I.
- **Input methods**: Windows, the Japanese input method on, idle and with `ka` being composed (a
  composition was confirmed from the page's `compositionstart`). While composing, every chord arrives as a
  `Process` key flagged composing; the real key follows for some and never for F6, F9, Ctrl+B, Ctrl+P and
  Ctrl+Shift+P. omriss does not act during a composition, so these cannot fire. Linux: fcitx5 with Mozc;
  **no chord of the sixteen reaches the page while composing**.
- **Screen readers**: the readers' own key lists (NVDA 2026.3.2 user guide; JAWS `Keystrokes.txt`, undated;
  Narrator's appendix and chapter 2, undated; Orca's help, GNOME 51). "Free" means not in the list without
  the reader's own key. Not read: Orca's key-binding page; JAWS's HTML help (refused). Readers also take
  Ctrl alone, Shift alone (NVDA), Ctrl+Alt with arrows, Alt+Up and Alt+Down (NVDA) and bare letters in
  browse mode; none of the sixteen is one of these.
- **Layouts**: Windows only (US 00000409, German 00000407, French 0000040C, Japanese 00000411, Arabic
  00000401), each confirmed on the window that takes the keys; the key sent is the one that prints the
  chord's character on that layout. **Arabic has no Latin key for `?`, `b`, `p` or `` ` ``**: those rows
  are "not sent". Why nothing reaches the page for Ctrl+Shift+0 (German Ctrl+=, French Ctrl+0) was not
  established. On Linux the layout could not be changed on this machine's display server.
- **Reach**: from the conventions' notes and from the chord's modifier count on each layout. Not measured:
  a laptop without an F-row.

Raw records: the Windows checks' `keys:` lines (run 50457874655 on `wip/081-study`) and the Linux logs, in
the PR's report.

## 12. The study decided (2026-12-19)

PR 1 (`a56865d`) is accepted. Its table (§11.3) is the evidence, and each "Open" there is decided here.
The layouts and WebViews columns were measured. The conventions and readers columns were read from
published lists, and are weaker evidence.

### 12.1 Keys

| Key | Command | Decision and reason |
|---|---|---|
| **F1** | Help: Quick Actions, opened at "Keys here" | **Yes.** It is the convention on Windows and GNOME, it reaches the page the same on all five layouts, no WebView acts on it, and no screen reader takes it without its own key. The toolbar's Quick Actions button remains for a keyboard without an F-row |
| **F6**, **Shift+F6** | Next area, previous area: toolbar → Document Map (if shown) → Writing Area → Preview (if open), and round | **Yes.** It is Microsoft's "next pane", and the same on all five layouts. "Go to toolbar", "Go to Document Map" and "Go to Writing Area" stay in Quick Actions without keys |
| **F9** | Show or hide the Document Map (RFC-087) | **Yes.** It is GNOME's key for a side pane, and the same on all five layouts. Hiding the map while focus is in it moves focus to the Writing Area; otherwise focus stays where it is |
| **Ctrl+,** | Settings (after item 9) | **Yes.** It is the convention on GNOME and macOS, and reaches on all five layouts, with the matching rule of §12.2 |
| **Ctrl++** (also **Ctrl+=**), **Ctrl+-**, **Ctrl+0** | Larger text, smaller text, normal text size (RFC-080) | **Yes, as a set or not at all.** Text size is the most common need of the readers RFC-080 serves, and these are the keys every browser taught them. Without §12.2, Ctrl+= fails on German and Ctrl+0 on French. With §12.2, the `+` and `-` keys work on all five layouts, and Ctrl+0 is the physical 0 key on French (Ctrl+à). **PR 3 measures all three on the five layouts. If any of them fails on any layout, none of the three is bound**: a set without "back to normal" misleads (the dev team's argument, accepted). The steps are the sizes RFC-080 offers, each press says the new size in the status bar, and past either end it says it is the largest or smallest offered. The commands' names never say "zoom" (RFC-080 §5.4.10) |
| Ctrl+/, Ctrl+? | — | **No.** F1 is help; Ctrl+? needs Shift everywhere, and Arabic has no key for it |
| Ctrl+\\, Ctrl+B | — | **No.** On German and French Ctrl+\\ is AltGr and reaches the page as a plain `\`. Ctrl+B means Bold everywhere |
| Ctrl+P, Ctrl+Shift+P, Ctrl+` | as today | **Kept.** No measured failure. For Ctrl+`, the keyboard reference says which key it is on German, French and JIS (the key left of 1), and that the plain file text is always in Quick Actions |

### 12.2 Matching a key that prints a character other than a letter

§8.5 left this to the study, and the study shows the rule:
- A binding to a **printable ASCII character that is not a letter** matches `KeyboardEvent.key` equal
  to that character, **with Shift ignored**: the layout decides whether Shift is needed to print it
  (Arabic's `,`, US's `+`).
- If the printed key is not ASCII (a dead key, or a non-Latin character), it falls back to the
  physical code, with Shift matched as written.
- Letters keep §8.5's rule, in which Shift is part of the chord (Ctrl+P is not Ctrl+Shift+P).

Unit tests cover the five layouts' events for every bound key.

### 12.3 Not measured, and recorded

- **Sticky Keys:** the runner does not latch an injected modifier, so a machine cannot show the real
  path. Windows documents that a latched modifier is delivered as held for the next key, so a chord
  reaches the page with `ctrlKey` set. This is **recorded as unverified**, and there is no further route
  without a virtual input device. Every bound chord has at most two modifiers. F1, F6 and F9 have none,
  and every action is in Quick Actions.
- Linux layouts (this machine's Xwayland cannot change its keymap), KDE's current defaults, and JAWS's
  current list. The decisions above do not depend on them: each rests on measured Windows layouts.

### 12.4 What PR 3 also does

- **The key study leaves the default Windows run.** It added 12 minutes to every run, for a record that
  is now taken. `keystudy` stays as an item that runs only when the workflow is started with it. The
  decided keys become **judged** rows of the existing layouts step, each with a red proof.
- The reference page states §12.1's keys for users, and §12.2's rule in words, without the rule's
  terms ("the key that prints +").

### 12.5 The GUI harness on Xwayland 26 (before PR 2)

Since `xorg-xwayland` 26.1.0 (2026-12-18), a Ctrl press injected through XTEST does not register, so
every `scripts/gui/` script that sends a Ctrl chord fails. The cause is outside the repository, but the
harness is a release gate:
- `scripts/gui/` sends modifiers with `XkbLockModifiers` around the key, as the study's `xkey.c` did,
  and unlocks them after.
- Before a run, a **self-check** sends Ctrl+P and requires Quick Actions to open. If it does not, the run
  fails at once with "the harness cannot send Ctrl on this display", never as a failure of omriss.
- `regress-commands.sh` passes again. The self-check's red proof is the plain XTEST path on this
  Xwayland.

## 13. Item 11 accepted; round before the tag (2026-12-20)

**Accepted:** PR 2 (`9a12351`, `1e479ce`, `55fe06b`, `5989f48`), PR 3 (`e7e4efd`, `b0a1468`, `fe6a60a`), and the
harness (`9353949`). Answers to the reports' questions:
- **Accepted as built:**
  - the toolbar's overflow waits for RFC-080 §5.6 (0.20.0);
  - the area keys come from a static table, held both ways against the reference page;
  - the welcome line is always shown;
  - "All keyboard shortcuts" is a view in Quick Actions;
  - F6's order follows `data-focus-area`;
  - Space only on cards;
  - card focus follows only after the first Up or Down.
- **German Ctrl+=** is not judged: German prints `+` on its own key, and Ctrl++ is judged on all five.
- **"Quick Actions" keeps its name** (RFC-080 §13).
- **When PR 3's round is accepted, RFC-087 moves to `done/`.**

**Before the tag** (an independent review):
1. **A message that waits for the user is never replaced** (RFC-080 §5.4.8).
   - Since PR 2, a refused key writes its reason into the one status slot: Alt+Left with nowhere to go,
     Undo with nothing to undo. So does each text-size step.
   - A failed save's message then disappears. Routine messages get their own line; the waiting message
     stays until dismissed.
   - Test: a failed save, then Alt+Left. The failure is still shown.
2. **No application key acts while a transient container is open.** That includes the Map's row menu
   (today F9 hides the map under it, and F1 and Ctrl+, open over it). A test for each key with the menu
   open.
3. **The overview's moves restart with each pane.** The script's memory (`taken`) is reset when the pane
   is built. Today the first Down after returning to the overview does not move focus.
4. **"Keys here" lists the area focus was in when Quick Actions opened**, recorded at the moment it opens
   (§11.1.7). Today it follows the view mode, and lists Writing and Map whenever the map is shown.
5. **`aria-keyshortcuts` on every control that has a key**, not only the toolbar's (the map's Hide button
   has F9).
6. **The CHANGELOG says what changed for keys users already had:** the tree no longer takes Alt+arrows,
   which now go Back and Forward.
7. **The Undo contract is stated as the code does it** (`history_keys.rs`). Today's sentence leaves out
   that Redo brings the typing back.
   - en: "Undo takes back the typing not yet applied, as one step; Redo brings it back."
   - ja: 「元に戻す」は、まだ反映されていない入力をまとめて取り消します。「やり直し」で、その入力が戻ります。
8. **The harness:** `action_cost.py` sends its chords through the XKB path too. On Xwayland 26 it types "z"
   and "y" and times that, and reports numbers with no error.
9. **Japanese:** `dialog.settings.intro` becomes 「ここで選んだ内容は、すぐに反映され、保存されます。」, in line
   with the other notices. The Writing Area is 編集エリア (RFC-080 §13).

## 14. Round 2 accepted (2026-12-20)

**Accepted:** `20d7a2f`, `737b1d8`, and the harness repairs (`d07f240`, `1fcab29`, `cb57f1e`, `2b1171c`).
- A waiting message is never replaced, and routine messages have their own line.
- No key acts under the row menu.
- The overview's first Down works.
- Keys here follows focus (`Part`).
- `aria-keyshortcuts` is on every control that has a key.
- The Undo sentence is the code's.
- `action_cost.py` is on XKB. Its red/green proof is the old tool's 83 ms "Undo", which never reached the
  page.

The answers:
- **`Part` and `.status-routine`** are accepted as built.
- **The two flakes:** 0 of 20 each, the cause not found. Recorded as unexplained; no more runs are asked.
  If either fails again, the run's trace is kept and the cause is found before that build is accepted.
- **A test key is a key the application never binds.**
  - The injected late key moves from F9 to F13, and the `stopImmediatePropagation` workaround goes.
  - A test checks that the late key is not in the binding table.

**RFC-087 moves to `done/`** when this RFC's round-2 items are on `main` (§11.2), with this commit.

## 15. Round 3 accepted (2026-12-21)

**Accepted:** the late keys F13 and F14. F10 also became F14, which is right: F10 is GTK's menu key. A
test reads the keys from the script and finds no binding for either.
