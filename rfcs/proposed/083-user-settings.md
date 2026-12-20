# RFC-083: User Settings

**Project:** omriss — Omriss Editor
**Milestone:** M16 — Readable and operable (0.19.0)
**Status.** Proposed
**Document type:** Detailed RFC design
**Primary audience:** Architect, UI/UX designer, Rust developer, QA engineer
**Depends on:** RFC-036, RFC-079, RFC-059 (§12, landed)
**Related RFCs:** RFC-068, RFC-073, RFC-080, RFC-081

---

## 1. Summary

One Settings dialog, a small set of settings that all work, saved so they
are never lost, and designed for the people RFC-080 serves: findable from
everywhere, few and plainly named choices, each showing its effect, instantly
applied, always reversible, and bounded so no combination can make the app
unusable.

Approved by the owner on 2026-11-26 (plan:
`.git-exclude/specs/omriss-plan-accessibility-keyboard-rtl-draft.md`).

## 2. Findings (2026-11-26)

| Finding | Where |
|---|---|
| Three settings stored; **only `recent_files` is used** — `font_size` and `line_wrap` are saved and loaded and read by nothing | `crates/app/src/storage/settings.rs` |
| **The language is not saved**; it is detected at every start (RFC-073 §4.5, not built) | `main.rs`, `toolbar.rs` |
| The only settings UI is the unlabelled gear popover holding the language select | `toolbar.rs` |
| **An unparsable settings file silently resets every setting**, and the next save writes the defaults over it | `settings.rs` `load()` / `save()` |
| **Saves are not atomic** (`fs::write`): a crash mid-write truncates the file, which then triggers the full reset | `settings.rs` `save()` |
| The window opens at 1080 × 720 every time | `main.rs` |

## 3. The settings

| Group | Setting | Visible | Source of the need |
|---|---|---|---|
| Display | Text size | **always** | RFC-080 §5.1 |
| Display | Colors | **always** | RFC-080 §5.1 |
| Display | Font for writing | disclosure | RFC-080 §5.1 |
| Display | Line spacing | disclosure | RFC-080 §5.1 |
| Language | Language | **always** | RFC-073 §4.5 |
| Editing | Wrap long lines | disclosure | RFC-080 §5.5 |
| Privacy | Remember recently opened files (on / off) | disclosure | RFC-036; owner, 2026-12-04 |
| Privacy | Clear the recent-files list | disclosure | RFC-036 |

Nothing else until a finding asks for it [COGA 4.6.3, 4.7.4].

Also persisted, not shown as settings: window size and maximised state (not
position — it breaks when a monitor is disconnected); which disclosures the
user left open.

## 4. Dialog design

1. **Findable from everywhere** [COGA 4.6.1]: a toolbar button with the word
   "Settings" and its icon; a Quick Actions entry. A key only if RFC-081's
   study gives one.
2. **Always visible:** text size, colors, language — on one screen without
   scrolling even at 200% in the default window (RFC-079's layout check).
   Older users are the least likely to go looking [NNG]; a user stuck in a
   language they cannot read must still find Language. **Each language is
   named in itself** ("English", "日本語"), never translated.
3. **Disclosures that do not confuse** [COGA 4.3.2, 4.9.3]:
   - the disclosure names what is inside ("More display options: font, line
     spacing");
   - a visible, labelled control, never hover; left open, it stays open;
   - **never labelled "Advanced"** — it tells readers who already blame
     themselves that the options are not for them;
   - **a hidden setting that differs from its default is announced on the
     disclosure** ("2 changed"), so the app never looks different for a
     reason the user cannot see.
4. **Each choice shows its effect** before and as it is chosen: text sizes
   written at their size; fonts in their own face [LV 3.3.2]; colors as
   sample text on its background **with the name in words**, never a bare
   swatch. "Same as my computer" says what that is now ("currently: Dark").
5. **Applied and saved at once** — no Apply or OK to forget. The user's place
   in the document stays in view while it changes (RFC-080 §5.4 rule 9).
6. **Reversible** [COGA 4.5.2, 4.9.4]: "Reset to defaults" says what it will
   change, asks once, covers hidden settings, and can itself be undone from
   the same place.
7. **Bounded:** no free color picker, no size beyond 200%; every combination
   passes the layout check; the dialog scrolls at any size [LV 3.7.1]. There
   is no state a user cannot get back from, which is why there is no hidden
   recovery switch.
8. Built to RFC-080's clarity rules, contained and keyboard-complete
   (RFC-059 §12), every control labelled. It replaces the gear popover.

## 5. Storage

- **Never lose settings silently.** A value that fails to parse resets that
  value only. An unreadable file is kept as `settings.toml.bak` before
  anything overwrites it, and the user is told once, in words, near where
  they are (RFC-080 §5.4 rule 8).
- **Atomic writes:** a temporary file renamed into place — the technique
  RFC-068 plans for documents; one helper if both land.
- `font_size` is replaced by text size; old files load without it.
  `line_wrap` keeps its name and becomes real.
- RFC-036's invariant holds: settings never contain document content.

## 6. Non-goals

- Per-document settings.
- Settings sync across machines.
- Import and export of settings.

## 7. Validation

- Storage: round trip; one bad value keeps every other value; an unreadable
  file is backed up and reported; a write interrupted mid-way leaves the
  previous file intact.
- Every setting changes what it says — level-2 tests, and the layout check for
  every combination.
- The always-visible set fits without scrolling at 200% — layout check.
- Keyboard-complete and screen-reader-labelled — `scripts/gui/` and AT-SPI;
  Windows by the owner.
- Restart: every setting, the language and the window size survive.

## 8. Acceptance criteria

- No stored setting is read by nothing.
- No path loses a user's settings without telling them.
- The dialog meets RFC-080 in every palette and size, and replaces the gear
  popover.

## 9. Sources

As in RFC-080 §9.

## Owner's note on recent files (2026-12-04)

From the 0.18.0 Windows run: the recent-files list is useful, but the user's
privacy must be treated carefully. So the list has its own *Privacy* group:
- remembering can be turned off;
- the list can be cleared.

Turning remembering off also clears the list, and the confirmation says so.
The default stays on, as today. Where the list is shown (the Welcome screen)
is unchanged. The settings file stores paths in plain text, and
`SECURITY.md` says so.

**Owner's finding, 2026-12-04 (the 0.18.0 Windows run):** the recent-files list
appears only on the Welcome screen. Once a file is open, there is no way to
reach it. 0.19.0 gives it a place that stays reachable while a document is
open: a visible "Open recent" next to Open in the toolbar, and the same in
Quick Actions. It is subject to the Privacy group above: if remembering is
off, there is nothing to show, and the control says so instead of
disappearing (RFC-080 §5.4 rule 11).

## 10. Storage first: 0.19.0 item 4 (designed 2026-12-04)

§5 is built before the dialog (item 9), so that the dialog stands on storage
that cannot lose anything.

**§2's findings, read again.**
- **Settled since they were written: writes are atomic.** `save_to` goes
  through RFC-068's `write_durably` (since 0.18.0).
- **Worse than written: one damaged value resets every setting.** And **every
  write path is a read-change-write:**
  - opening a file adds it to the recent list;
  - hiding the map records it.

  Each loads, gets the defaults from a damaged file, and writes those
  defaults over it. So the first ordinary action after a damage destroys the
  user's settings for good.

The design:

1. **One loader, three outcomes:**
   - **Read**: every value is used.
   - **Repaired**: the file is TOML, but some values are wrong. Each wrong
     value takes its default, and the rest are kept.
   - **Unreadable**: the file exists but cannot be read, or is not TOML.

   A missing file is not a fault: it is "Read" with the defaults.
2. **Values are read one by one.** A wrong type, or an out-of-range value (a
   text size that is not one of the five), resets that value only. Each
   reset is named in the outcome.
3. **Keys this version does not know are kept** and written back unchanged.
   A settings file written by a newer omriss survives a run of an older one.
4. **An unreadable file is moved aside before anything is written.** It is
   renamed to `settings.toml.bak`, replacing an older backup, and only then
   is a new file written. **If it cannot be read or moved** (permissions),
   omriss runs on defaults and **writes no settings in this session**. It
   never overwrites what it could not read.
5. **One writer, through one in-memory copy.** The settings are loaded once at
   start and held by the shell. Every change goes through one function that
   changes the copy and writes it. The read-change-write paths in
   `actions.rs` and `remember_document_map_in` go. A source test forbids
   `AppSettings::load` anywhere but start-up.
6. **The user is told once, in words, near where they are** (RFC-080 §5.4
   rule 8):
   - when the file was **repaired**: which settings were reset;
   - when it was **unreadable**: that defaults are in use and the old file is
     kept as `settings.toml.bak`, at its full path;
   - when settings **cannot be saved** in this session: that, and why.

   The notice stays until dismissed, and is in both locales. It uses the
   component RFC-071's warning uses if that fits; otherwise the report says
   why not.
7. **The language is remembered** (RFC-073 §4.5): an optional BCP 47 tag.
   - **Absent means "follow the computer",** detected at start as today, so
     nothing changes for anyone who never chose.
   - Choosing a language stores it.
   - An unknown tag is a wrong value (rule 2).
   - Whether the dialog also offers "Same as my computer" is item 9's
     decision.
8. `font_size` and `line_wrap` stay as stored until item 10 makes them real.
   Old files load unchanged.

## 11. Storage reviewed: round 2 (2026-12-08)

Commit `fff01a3` was reviewed and is **not yet accepted**. A damaged file is moved aside before any write,
and an unreadable one is never written. Two ways of losing settings remain, and both come first.

1. **Two omriss processes must not overwrite each other.** Today each process writes its whole start-up
   copy, so B's recent list, without X, removes the X that A just added. The old load-change-save merged
   them; one copy per process broke that.
   - **Decision:** every write first runs the start-up reader, applies the change to what it read, and
     writes that.
   - The outcome of that read is handled exactly as at start: a file that is not TOML is moved aside
     first, and a file that cannot be read is not written.
   - The in-memory copy becomes what was written.
   - Still one writer function, `SettingsStore::update`.
   - Level 2 test: two stores on one path, interleaved changes, nothing lost.
2. **A value this build cannot read is kept in the file as written**, until this build writes that
   setting itself (a choice in the UI; for the recent list, an open). This session uses the starting
   value. Today the value is removed at the next write, so a newer omriss's `language = "fr"` would be
   lost to an older one. §10.3 (keep what you don't understand) wins over §10.2's "reset".
   - **The notice** names the setting at every start while the file holds it: true each time.
   - A recent list with some bad entries keeps the good ones (as built). It is named as "some entries of
     the recent files list", and those entries go at the list's next write.
3. **Comments, key order and formatting in a hand-edited file are kept.** Writes use `toml_edit`
   (already in the tree through `toml`; its licence is checked). Only the changed value's text changes.
4. **Every notice is true in every case:**
   - A file that could not be **read** is not said to be "not set aside". New text: "Your settings file
     {file} could not be read, so omriss left it as it is and is using its starting settings. Settings
     are not saved in this session."
   - The could-not-move text stays for the could-not-move case.
   - "Could not be saved": "omriss will try again the next time a setting changes". The notice is
     removed when a later write succeeds, because it is no longer true.
   - Dismiss is keyed by the notice, not by its row number.
5. **The failure paths are tested on every platform and as root:**
   - a non-empty **directory** at `settings.toml.bak` makes the move-aside fail everywhere (a unit test,
     not `cfg(unix)`);
   - a Windows check holds `settings.toml` open with `FileShare.None` while omriss starts: it is not
     read, not moved, and not written.
6. **Test reach:**
   - The source test uses the shared source-reading helper (RFC-064 §9f.6); today it cuts each file at
     its first `#[cfg(test)]`.
   - The `update` caller check finds any caller, not only the text `settings.write().update(`.
   - `regress-settings.sh` fails when the page cannot be read: every `page_has … && fail` gets a
     positive check first.
7. `locale.rs`'s doc comment says `AppSettings` has a language.
8. **Kept as built:**
   - a file that cannot be read is left in place;
   - `durable_write::move_aside`;
   - `on_language`;
   - a repaired file is rewritten only by the next change;
   - "no settings folder" is told once.
   - The Japanese was reworded by the architect (`8e1ec23`).
9. **Residual, recorded:** a second process can rename a file that the first one has just written over
   the `.bak`, in the window between its read and its rename. With item 1, the second process re-reads a
   whole file and does not move it; only a damage that happens exactly in that window is affected.

Handoff: `rfcs/handoffs/083-user-settings/task-breakdown-pr-plan.md` ("Round 2").

## 12. Storage round 2 reviewed: round 3 (2026-12-08)

`1dc49d1` and `46f7094` are **not yet accepted**:
- The two-process merge, the kept values and `toml_edit` are right.
- One path still loses settings, and a few notices can still be false.

The rule becomes simpler: **a file is written only by a write that has just read it.**

1. **A change that could not be written is replayed as a change, not copied as a value.** Today the
   carry-over copies A's whole stored value (for example, its recent list) over the file. A list that B has
   saved in the meantime is then lost again. Pending changes are kept as the changes themselves (open X;
   map hidden; language ja). The next write that can write applies them in order to what it read.
   - The test: two stores, a failed write in A, then two writes in B, then any change in A. Nothing B
     saved is lost.
2. **One rule for a file that cannot be read, at start and at every write.**
   - It is not written this time. The change stays pending, and the next change tries again.
   - **There is no "not saved in this session" state any more:** a brief Windows lock (Defender, OneDrive)
     must not stop saving until restart.
   - The notice: "Your settings file {file} could not be read, so omriss left it as it is. What you change
     is used now and saved when omriss can read the file again." At start, add: "omriss is using its
     starting settings."
   - The "could not be saved" notice goes when a write succeeds.
3. **A file that is missing, or was set aside, at a write** is written with the session's whole copy plus
   the change. The session's values are the user's settings, and there is nothing else to merge with.
4. **Notices are keyed by kind and cause, not by the path alone**, so a second, different notice is never
   dropped. **A notice goes when it stops being true:** "Repaired" loses each name as this build writes that
   setting, and goes when none is left.
5. **Line endings are as the docs say.** A file is written with the first line ending it has. The docs say
   "line endings stay, except in a file that mixes them, which is written with the first style found".
   `toml_edit` strips `\r`, so the style is restored after it, as today, from the first ending rather than
   from "any CRLF".
6. **Checks claim only what they prove:**
   - The Windows held-open step claims the notice text. "Moves nothing" is the system's own doing, and the
     "could not be saved" check could never fail, so both go from its claims.
   - The source test for one writer looks for the real write path (`write_durably` on the settings path),
     not the test fixture's name.
7. The Japanese of round 2 was read by the architect and kept.

Handoff: `rfcs/handoffs/083-user-settings/task-breakdown-pr-plan.md` ("Round 3").

## 13. Storage accepted; round 4 before the tag (2026-12-08)

**Accepted:** `1dc49d1`, `46f7094`, `ebf1d20` and `3d7ed5f`.
- Changes are replayed as changes. Compaction gives the same result as a full replay.
- A file is written only by a write that has just read it.
- Nothing is lost in the edit path, and no stale value goes over a newer one.
- The Windows red proofs fail at their rows.

**Round 4, before the 0.19.0 tag** (each finding is in a rare path, and each is a notice or a backup):

1. **A whole-file write reports every setting it wrote.** Today `written` lists the pending kinds only, so
   after a file found missing or set aside mid-session, "repaired" still says the bad value is kept in the
   file.
2. **A session that started on defaults and later reads the file** keeps its screen as it is (no
   unasked switch of language or map). Its notice becomes: "omriss can read your settings file again and
   saved your change to it. The other settings in it are kept and are used the next time omriss starts."
3. **A "could not be read" notice goes when a read succeeds**, not only when a write does. The test that
   asserted two notices with the file readable is corrected.
4. **A second set-aside in one session never replaces this session's backup.** It takes the next free
   name (`settings.toml.bak.2`, …), and its notice names it. The notice key includes the backup's name.
5. **Scripts check an earlier change that is not superseded**: the open made during the lock is in the
   recent list. Their comments say only what they check.
6. **The CHANGELOG says what is true of two windows:** they keep each other's settings, except changes made
   at the same instant. A lock is not built; this is recorded as the residual (§11.9).
7. `a_failure_is_told_once_until_a_write_succeeds` dismisses a notice, as its doc comment says.

## 14. Round 4 accepted: storage done (2026-12-09)

`ccb82e9` is accepted, and §13 is complete:
- a whole write reports every setting;
- "can read your settings file again" is said once, when the change is saved into the file that was read;
- "could not be read" goes when a read succeeds;
- a second set-aside takes the next free name;
- the scripts check the open made during the lock, with red proofs on Windows (runs `48083712763`,
  `48082806125`).

**Residual, recorded:** another omriss window's first set-aside can replace a `.bak` this window made (the
rule is per session). RFC-083's storage slice (0.19.0 item 5) is done.

## 15. The dialog: 0.19.0 item 9 (designed 2026-12-19)

§3 and §4 hold. This section says what item 9 builds, and what waits for item 10 (RFC-080).

**What item 9 builds:**

1. **The Settings dialog replaces the gear popover** (`toolbar.rs`, `SettingsPopover`).
   - **Opening it:** a toolbar button that shows the word "Settings" beside its icon, and a Quick Actions
     entry "Settings". There is no key unless RFC-081's study gives one.
   - **The dialog:** a real dialog (RFC-059 §12). Focus stays inside it, Esc closes it, and focus returns
     to the control that opened it. Every control is labelled.
2. **Its groups, in item 9:**
   - **Language, always visible.** Each language is named in itself ("English", "日本語"), plus "Same as
     my computer (currently: English)". The language is applied at once and saved (§10.7).
   - **Editing, a disclosure: "Line wrapping".** "Wrap long lines" **becomes real**: the writing fields and
     the plain file text wrap, or scroll sideways, as it says. Today `line_wrap` is stored and read by
     nothing, which §8 forbids.
   - **Privacy, a disclosure: "Recent files".**
     - "Remember recently opened files", on by default.
     - "Clear the list", which says how many files it will forget, asks once, and can be undone from the
       same place until the dialog closes.
     - Turning remembering **off also clears the list**, and the confirmation says so.
     - While it is off, nothing is recorded, and no recent list is written to the file.
3. **The Display group (text size, colors, font, line spacing) is not shown in item 9.** Item 10 adds it,
   with RFC-080's settings. A control that changes nothing is never shown (§8), and there are no
   placeholders.
4. **The disclosures follow §4.3:**
   - each names what is inside;
   - each is a visible, labelled control, never hover;
   - each stays open if left open, which is remembered;
   - none is "Advanced";
   - a disclosure says "1 changed" or "2 changed" when a setting inside it differs from its default.
5. **"Reset to defaults" (§4.6)** names the settings it will change, asks once, and can be undone from
   the same place until the dialog closes. It never clears the recent list: that is "Clear the list"'s
   job, said separately.
6. **"Open recent" (owner, 2026-12-04):**
   - **Where:** a toolbar button beside Open, with its word, and the Quick Actions entry "Open recent…".
     Both open one list: the files, newest first, each with its name and its folder written out.
   - **When it is empty, or remembering is off,** the list says so in words ("No recent files." /
     "Recent files are not remembered. You can turn this on in Settings, Recent files.") and never
     disappears (RFC-080 §5.4 rule 11).
   - **Choosing a file** opens it through the ordinary Open, so unsaved changes are asked about, and a
     file that is gone gives the ordinary open failure.
   - The Welcome screen's list is unchanged.
7. **The window's size and maximised state are remembered** (GitHub #10). Its position is not (§3).
   - At start the size is limited to the work area of the monitor the window opens on, so a smaller
     monitor never gets a window larger than itself.
   - It is written when the window is closed, and after a resize settles, so a crash does not lose it.
8. **Storage:**
   - new kinds of `SettingChange` (remember recent; clear recent; window size; open disclosures), under
     §10–§13's rules: each write reads first, changes are replayed, and values this build cannot read
     are kept.
   - `SECURITY.md` and `PRIVACY.md` say what remembering off does.
9. **Validation:**
   - level 2 for each setting: it changes what it says, it survives a restart, and Reset and Undo work;
   - the layout check gains the dialog with every disclosure open, and the Open recent list, in both
     languages and both window sizes;
   - Linux GUI and **the Windows checks, not the owner** (§7's "Windows by the owner" is withdrawn, owner
     2026-12-05): open Settings by button and by Quick Actions; change the language; turn wrapping off and
     see the field scroll; turn remembering off and see the list cleared and the words; Open recent opens
     a file; the window size survives a restart;
   - each has a red proof on the build before.

## 16. Item 9 accepted; round before the tag (2026-12-20)

**Accepted:** `01c4956`, `de1116d`, `8d99f0c`, `f18b66d`. Answers to the reports' questions:
- **The plain file text wraps by default** (RFC-080 §5.5).
- **Undo covers the last choice only.**
- **The toolbar's two rows at 640 px stay until RFC-080 §5.6** (0.20.0), and with it the toolbar's
  overflow (RFC-081 §3.3a). Settings never hides behind a menu (§4.1).
- **The monitor's size, not its work area**, because tao has no work area. It is recorded in
  `known-limitations.md`.
- **A file that is gone stays in the list** after a failed open. A removable drive may bring it back.

**Before the tag** (an independent review; 1 and 2 confirmed by the architect in `store.rs`):
1. **While remembering is off, no list is in the file, by construction.**
   - Every change is applied to the file as it is now. A change that would add paths (`Opened`,
     `RestoreRecent`) adds nothing when the file says off.
   - Every change that leaves remembering off clears the list **in the same write**. That covers
     turning off and the Undo of a Reset, so there is no gap between two writes.
   - **Undo of Clear is a change, not a value.** It puts back the cleared entries, merged with any opened
     since (newest first, no repeats). It never copies an old list over a newer one.
   - Two-window tests for each case.
2. **The dialog shows the language that is on screen** (the window's locale), never another window's
   choice from the file. Reset lists it by the same rule.
3. **A maximized start is held to the monitor too**: the size it returns to when un-maximized.
4. **Holding the size to the monitor writes nothing.** The kept size changes only when the user resizes
   the window.
5. **A minimized window writes nothing** about its size or maximized state.
6. **`PRIVACY.md` says only what is true.**
   - The system's file dialog may keep its own list of recent files. omriss's setting does not control
     it, and the text says so, with where each system keeps it.
   - "Writes no list" becomes "the list in the file is empty".
7. **The Undo test uses files that exist**, so it fails when the list is not refreshed.

## 17. Round 2 accepted (2026-12-20)

**Accepted:** `9499f40`, `10393d0`, and the Windows steps (`e1cb672`).
- No recent list is in a file that says off, by construction, in two layers, each shown to bite alone.
- The dialog shows the window's language.
- Holding, maximized and minimized windows write nothing.
- Each Windows step has its red proof. The weak "comes back" step was found by the dev team's own mutation
  and tightened.

**PRIVACY.md's Effective date is the architect's to set at the tag**, not the owner's. Item 9 is done.
