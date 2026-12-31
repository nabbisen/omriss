# Known Limitations

This page documents the intentional limitations and deferred features in the
current version of omriss.

---

## JSON Limitations

JSON is supported from 0.17.0. You can open a `.json` file, navigate its
structure in the Document Map, edit values, and save with the rest of the file
byte-for-byte unchanged. The following are deliberately not in this release.

### Structure Cannot Be Changed

You can change what a value *is*, but not what keys or elements *exist*. Adding,
deleting, renaming, and reordering keys and array elements are all unavailable.
On a JSON document those structure actions are not shown at all, rather than
shown greyed out — there is no committed plan for when they arrive, so
displaying them as blocked buttons would promise something undated.

**Why:** Those operations synthesize punctuation — commas, braces, brackets — at
positions the editor has to infer. That is where the real risk to your file
lives, and it is being designed separately rather than folded in alongside value
editing.

**Owner:** RFC-054 Phase 4 — designed, not yet scheduled.

**Workaround:** Use the "Show this part as text" action on a group or list to
replace that whole part with JSON you write yourself, or edit the file in a
standard text editor.

### Null Values Are Read-Only

A value that is `null` is displayed but cannot be edited.

**Why:** Changing `null` to a string, number, or object is a change of type,
which is a structure change rather than a value edit — the same reason as above.

**Owner:** RFC-054 Phase 4 — designed, not yet scheduled.

**Workaround:** Use the containing group's "Show this part as text" action.

### Strict JSON Only

Comments (`//`, `/* */`) and trailing commas are not accepted. A file using them
opens in the plain file text view, and the Document Map (and the editor area, if
you leave the text view) says the file could not be read as JSON — this includes most `tsconfig.json`-style and VS Code
configuration files, which are JSONC rather than JSON.

**Why:** JSONC is a different format with no single agreed specification.
Accepting it silently would mean guessing which dialect you meant, and guessing
wrong writes damage into your file.

**By design** (RFC-054) — no change planned.

**Workaround:** The file's text is open and nothing is lost. You can edit it
there (choose **Edit**; plain file text above 1 MB is read-only, see
[Size Limits](#size-limits)); once it is valid JSON, the structure appears in
the Document Map.

### Duplicate Keys Are Kept, Not Merged

If an object contains the same key twice, both appear in the Document Map and
each is edited independently. omriss will not drop one or combine them.

**Why:** Silently discarding a key would be a data loss, and which duplicate
"wins" varies between JSON parsers. Preserving what you actually wrote is the
safer answer even though the file is unusual.

**By design** (RFC-054) — no change planned.

### Other Structured Formats

TOML and YAML are not available yet; a `.toml` or `.yaml` file opens as plain
text. See [File Formats](./file-formats.md) for the current support table.

**Owner:** RFC-055 (TOML) and RFC-056 (YAML).

---

## Preview Limitations

### Raw HTML in Markdown Is Shown as Text, Not Rendered

Markdown preview used to render any HTML written directly in the document —
`<table>`, `<details>`, `<b>`, and so on — as live markup. As of this release,
raw HTML is shown as visible, escaped text instead: you will see `<table>`
rather than an actual table. Link and image destinations using a scheme other
than `http`, `https`, `mailto`, or a relative path (`javascript:`, `data:`,
and similar) are also no longer rendered — the destination is dropped and the
link text or image alt text is kept.

**Why:** The preview renders directly into the app's own window, not a
sandboxed browser tab, so live HTML or an unusual link scheme in a document
could run with the same privileges as the app itself. This was a real
trust-boundary gap (RFC-064): a document containing `<img src=x
onerror="...">` or a `javascript:` link could execute code the moment its
preview was viewed. Escaping is the fix; there is no sandboxing layer in this
release to render such HTML safely instead.

**By design** (RFC-064) — no change planned.

**Workaround:** The plain file text view (Ctrl+\`) always shows your source
exactly as written, HTML included. If you need to see how a document's HTML
actually renders, open it in a web browser or a dedicated Markdown renderer
outside omriss.

### Remote Images Wait Until You Ask

The preview does not load an image from a web address (`http:` or `https:`, or
written as `//host/…`) until you press **Load remote images** in the notice at the
top of the preview. Until then each one is a box that says "Remote image not loaded",
with its description and its address as text. Loading an image tells its server
your address and when you opened the document, which matters for a document someone
else sent you.

The choice is for the open document and this session only. It is not saved, so a
document you open again starts with its remote images waiting.

**By design** (RFC-064 §9e). See PRIVACY.md §4.

---

## Heading Style Limitations

### Underlined Headings Have Only Two Levels

A heading underlined with `===` (level 1) or `---` (level 2) moves between
those two levels like any other. It cannot go **further in** than level 2: there
is no underline for level 3, and going further would mean rewriting the heading
in `#` style, which omriss never does as a side effect of moving a section. The
same holds for a section that has a level-2 underlined heading under it. An
underlined heading behind a list or quote marker (`- `, `> `) is not changed at all;
one inside a list item that is indented under it is changed where it stands, and not
moved out of the list.

**Why:** setext has `===` and `---`, and nothing else. The Document Map says so
where the button is off.

**Workaround:** Open the plain file text view (Ctrl+\`), choose **Edit**, and
change the heading to a `#` heading there (or in an external editor); then it
moves like any other.

---

## Navigation Limitations

### Closing the Window Does Not Warn About Unsaved Changes

Closing the window while an edit is unsaved discards that edit without asking.
Opening another file or starting a new one *does* warn; only window close does
not.

**Why:** The window-close guard was never built, though it has been part of the
design since v0.3.0. Recorded against RFC-016.

**Owner:** RFC-069 §2.2 (RFC-016 is where it was first specified). **Not in
0.18.0:** the desktop framework (dioxus-desktop 0.7.9 and 0.7.10) cannot veto a
window close, and a workaround that hid and reshowed the window could leave
unsaved work in an invisible process. The clean fix is one change upstream.

**Workaround:** Save with Ctrl+S before closing. The saved file on disk is never
affected — only edits you have not yet committed are lost.

---

## Typing Limitations

### On Linux, a Word Still Being Composed Can Arrive in the Section You Open

If you open another section while an input method (Japanese, for example) is still
composing a word, and the word is begun in the instant between your click and the
new text appearing, the word goes into the section you opened, not the one you
began it in. It is on screen there. That instant is normally a few milliseconds.

- **In a section's text, or a JSON text value,** Ctrl+Z takes the word back. If
  you typed on in that box without saving, the same Ctrl+Z takes that typing back
  too, and Ctrl+Y brings both back.
- **Where the word makes the value invalid** (a JSON number, or a part of a JSON
  file shown as text), omriss says so and does not write it to the file, and
  Ctrl+Z does nothing there: delete the word.

While the word is still unfinished, Ctrl+Z is the input method's, and the word is
dropped.

**Why:** omriss checks, before it changes what a box shows, that the box holds
nothing it has not received. On Linux, the web view does not show a word that is
still being composed to that check. Seen with fcitx5 and Mozc. Windows was not
checked for this case.

**By design** (RFC-090 §9) — no change planned.

### In Korean, the First Ctrl+S or Ctrl+Z While a Syllable Is Composing Is the Input Method's

While a Korean syllable is still being composed (it is underlined), the first Ctrl+S or Ctrl+Z is taken by
the input method and not by omriss: it finishes or drops the syllable. Press it again: now it saves or
undoes. omriss does this on purpose, so that a key that belongs to an input method is never also a
shortcut (RFC-081 §8.7).

**By design** (RFC-081 §9.7) — no change planned.

---

## Feature Limitations

These features are intentionally absent in this release:

| Feature | Status |
|---------|--------|
| Plugin / extension system | Deferred — see Future RFC-C |
| AI writing assistance | Deferred — see Future RFC-D |
| Real-time collaboration | Deferred — see Future RFC (not started) |
| Cloud synchronization | Out of scope by design |
| Mobile application | Out of scope by design |
| Web / browser version | Out of scope by design |
| Multi-document workspace | Deferred — RFC-057 |
| TUI / CLI companion | Deferred — see Future RFC-F |
| Word-by-word undo while typing | Deferred — RFC-081. Ctrl+Z takes back all typing since the last save or change of place, and Ctrl+Y brings it back |

---

## Text Size Limitations

Settings offers five text sizes: **Normal (100%)**, **Large (125%)**, **Extra large (150%)**, **Very large
(175%)** and **Largest (200%)**. A size is offered only if omriss's layout check finds nothing wrong at it,
anywhere: in every view and dialog, in English and in Japanese, in four window sizes (from the default window
down to 540 by 360, which is what the screen shows when the operating system's own text size is 200%). The
check is run again whenever the layout changes, and it is the same for every size.

What changes as the text grows, so that it still fits:

- **In a narrow window the Document Map is a panel**, not a column: a strip at the edge opens it over the
  Writing Area, and it closes when you choose a section, press Esc or F9, or press Close. The Writing Area never
  gets narrower than about 55 characters.
- **Buttons leave the toolbar when there is no room**, one whole button at a time (Forward and Back first;
  Settings, Save and Open last). Every one of them is still in **Quick Actions**, under *Toolbar*, with its keys.
  Quick Actions' own button never leaves.
- **Messages that wait** (a failed save, a changed outline, a notice about your settings) stand at the top of
  the Writing Area, not in the status bar, and scroll there if there are many.
- **The file name in the status bar ends in an ellipsis** when even the name is wider than the room; its whole
  path is in the bar's title.
- **The path above the section, the breadcrumb, ends in an ellipsis** too, with its whole text in its title.
- **A field's text may be longer than the field**: it scrolls, as in any program. (A hint, a label or a button is
  never cut.)

A settings file that asks for another size (180, say, or a word) is read as a wrong value: the page is shown at
the normal size, you are told, and the file keeps what it said.

omriss also follows the operating system's own text size (on Windows, Settings, Accessibility, Text size; on
GNOME, Large Text), and the two multiply. What is checked is the window in CSS pixels, so the operating system's
size is covered as the window it gives: **a window smaller than 540 by 360 is not checked**, and below it parts
of the page can run past the edge.

The check runs in a headless Chromium on every change; on Windows the real WebView2 runs the same
measurement on every size and the page-width gate (the page is as wide as the window, at every size, in both
languages, with Wrap long lines on and off); on Linux the real WebKitGTK is checked for Quick Actions and
Settings at 175% and 200% in a window 540 pixels wide. The other views are checked in Chromium alone on Linux.

## Colors Limitations

- **Windows 11's own contrast themes** (Aquatic, Desert, Dusk, Night sky) are not checked by a machine: the
  test machines have only the four classic ones (High Contrast 1, High Contrast 2, High Contrast Black and High
  Contrast White). They are handled the same way (the page draws no colors of its own under any contrast
  theme), but nobody has looked at them yet.
- **Light and Dark are as they were.** In those two, muted and accent text on a selected row is a little under
  4.5:1. The two high-contrast choices have no such exception. The remaining Light and Dark cases are in
  RFC-080 §5.4.5 (0.19.0, PR 5).
- **"Same as my computer"** follows the computer's own light/dark and "more contrast" settings when omriss
  starts and while it is open. A computer that offers neither is read as Light.

## Pictures Beside the Words

- **Nobody has been asked what the pictures mean.** RFC-080 §5.4a says older readers are asked, before they read
  the word, what each picture means, and that a picture most of them misread is taken out. That test needs people,
  and has not been done: the pictures are Microsoft's Fluent UI System Icons, chosen where a familiar picture
  exists, and they are always beside their word, so a picture that is misread costs nothing.
- **Some buttons have none, on purpose.** Where no familiar picture exists, or a second one would look like its
  neighbor's, the button is a word only.
- **On a very short line the Up button loses its picture** and keeps its word (the path would be cut otherwise).

---

## Platform Limitations

See `PLATFORMS.md` for the full platform support matrix. Key notes:

- **Unsigned macOS builds**: Gatekeeper will warn. Right-click → Open to bypass.
- **Linux Wayland**: Runs via XWayland; native Wayland support follows upstream.
- **File dialogs on headless Linux**: with no desktop file-chooser portal and no `zenity`, the dialog cannot open. omriss says so in a message at the top of the Writing Area when that is known at once (the usual case: it is known within a third of a second), and for Save As says that nothing was saved. A dialog that fails more slowly than that, for instance a portal that has to time out first, still looks like a cancel and shows no message. Opening a file by giving its path to `omriss` does not need the dialog.
- **Linux: omriss may open your Markdown files without your having chosen it, once its
  desktop entry is installed.** 0.18.0 installs no desktop entry itself: the release
  tarball carries one, and a package that installs it (the planned Flatpak) or you, by
  hand, registers omriss as *an* application for Markdown (`.md`) files, in the "Open
  With" list. It never sets itself as the default, and it does not register for JSON at
  all. But a desktop where you have never chosen a Markdown editor uses the first
  registered one in alphabetical order, and omriss's name can sort before GNOME Text
  Editor or Kate, so `.md` files may open in omriss. A default you chose before is never
  changed. To choose another, use your desktop's Default Applications setting, or run
  `xdg-mime default <application>.desktop text/markdown` (for example
  `xdg-mime default org.kde.kate.desktop text/markdown`). `gio mime text/markdown`
  shows what is chosen now.
- **A save makes a new file, so some file properties are not carried over.** A file
  with several hard links becomes a separate file after you save it; extended
  attributes (macOS Finder tags, for example) are dropped; a file owned by someone
  else that you are allowed to write is yours afterwards. Permissions, and symbolic
  links, are kept on Linux and other Unix systems (the link stays a link and the file it points
  to is saved). On Windows permissions are the folder's, not copied. Why, and what
  each system guarantees after a power cut, is in *How omriss Treats Your Text*.
- **A file whose name is not valid text is not added to Recent Files.** Names on
  Linux can hold any bytes, and the recent-files list is a text file that cannot
  hold a name that is not text without turning it into a different name. Such a file
  opens (from the command line, from your file manager, or from the Open dialog) and
  saves at its own path as any other does; omriss just does not remember it. Its name
  is shown in the title and status bar with the unreadable bytes replaced by the
  replacement character (U+FFFD).
- **Linux: a message is said by the window, not by the page.** A failed save, the notice
  about a change of outline and a notice about your settings stand at the top of the
  Writing Area. WebKitGTK, the web view omriss runs in on Linux, does not tell assistive
  technology about text that appears in a live region (measured on WebKitGTK 2.54.6 with
  every form a page can write), so Orca would say none of it. omriss therefore says each
  message itself, once, when it arrives, through the window's own accessible object (the
  accessibility toolkit's `notification` signal; Orca speaks it as an announcement:
  assertive for a failed save and a settings notice, polite for the structure notice).
  It needs ATK 2.50 or later (at-spi2-core 2.50, 2023; the GNOME 51 runtime has it); with
  ATK 2.46 to 2.49 omriss uses the older text-only `announcement` signal; with an older ATK
  the window says nothing, and the message is still there to read, and Tab and F6 reach its
  buttons. It does not move the keyboard focus to the message: the next Space or Enter you
  type would press its button. Orca (51.2, the one measured) says the message whether or not
  omriss is the active window. A message is said when it arrives and not again: if your
  screen reader is not running at that moment you do not hear it later; the message stands
  in the page, and Tab and F6 reach its buttons. A screen reader that ignores applications
  that are not active was not measured. On Windows the engine announces the message once,
  when it arrives.
- **Linux screen readers: the section-actions button is announced as a "combo
  box".** The "…" button on a Document Map row opens a menu — Move up, Rename,
  Delete and the rest — and omriss says so to assistive technology
  (`aria-haspopup="menu"`). WebKitGTK, the web view omriss runs in on Linux,
  exposes *any* button that says it opens a popup as a combo box, so Orca reads
  "combo box" where it should say "menu button". Checked on WebKitGTK 2.54.1 with
  a plain page that has none of omriss's markup. The button still does what it
  says: it opens the menu, and the menu's items carry the reason when they are
  unavailable. omriss keeps the correct
  markup rather than hide that a menu opens; this is a mapping on the platform's
  side. Windows and macOS were not checked.

### On Linux, omriss Can Close at Once if an Assistive Technology Stops or Restarts While You Type

If a screen reader or another assistive technology stops, starts or restarts at the
moment a key is pressed in omriss, omriss can close at once, without a message. It is
rare: it needs the last assistive technology to go away in the few milliseconds in
which a key press is being handled.

- **What is lost:** what you typed since you last saved (Ctrl+S). omriss does not
  save a copy of your work by itself.
- **What is not lost:** a file you saved is never damaged. A save writes a new file and
  puts it in place only when it is whole, so after a close at that moment the file is
  either the old one or the new one.
- **What may be left beside it:** a hidden file in the document's folder (for `notes.md`,
  one named `.notes.md.omriss-` and some digits and letters, ending in `.tmp`). It holds
  the text that was being saved, whole, **which may be newer than the document**: after
  such a close it can be the only copy of your last changes. If the document lacks them,
  open that file (in a text editor) to recover them, copy what you need into the document,
  and then delete the file. A file manager hides names that start with a dot: press
  Ctrl+H in most of them to show hidden files. omriss never deletes this file itself;
  a later version is intended to offer to recover it for you.
- **What to do:** save often while you change, start or stop assistive technologies.
  Opening omriss again is enough; nothing needs repairing.

**Why:** it is a defect in GTK 3, the toolkit omriss runs on in Linux. While GTK is
handing a key press to the accessibility bridge, the bridge can take its own
listener away, because the last assistive technology has gone, and GTK then reads a
list that no longer exists. It was reproduced in a small GTK 3 program of a text
entry with nothing of omriss in it. Windows does not use GTK, and is not affected.

**Upstream** — omriss cannot change it; no change in omriss is planned.

---

## Size Limits

Three limits protect your computer and your file. Each is one number, fixed in
the program (not a setting: a limit you could raise would not protect).

- **Files above 100 MB are not opened.** omriss checks the file's size before it
  reads a byte, whichever way you open it (Open, a recent file, the command line,
  or Reload), and says so; the file is not touched. Markdown at 100 MB opens in
  about a second and uses about half a gigabyte; the limit is where that is still
  comfortable.
- **A JSON file with more than 1,000,000 values is shown as plain file text, not
  as a structure.** What a structure costs is per value, not per byte (about
  700 bytes of memory each), so a file of tiny values (`[1,2,3,…]`, one value per
  two bytes) would otherwise fill memory at a small size. omriss counts as it
  reads and stops at the limit, so memory stays bounded; the Document Map says why,
  and the text is there to view (and to edit, when it is small enough, below).
  The structure is not lost: below the limit it is shown.
- **Plain file text above 1 MB is read-only.** The text area sends its whole text
  to the application on every keystroke, so typing gets slower as the text grows:
  measured with real keystrokes, the median keystroke took 50 ms at 0.5 MB, 80 ms
  at 1 MB, 110 ms at 2 MB, 307 ms at 5 MB and 637 ms at 10 MB. 1 MB is the largest
  size at which a keystroke takes 100 ms or less. Above it the view shows the text
  (reading is not limited: 100 MB scrolls) and says it is too large to edit here;
  the file is not changed. A section's or a value's own text area is not
  held to this rule, and is as slow as the text in it is large. A cheaper editor
  for large text is planned.

---

## Performance Limitations

- Documents larger than ~50 000 words may cause noticeable pause after
  committing an edit (re-indexing is synchronous and full).
- Very deep heading trees (>50 levels of nesting, which is unusual) are
  supported but not performance-optimised.
- JSON documents are re-parsed in full after each **committed** edit and each
  undo — never incrementally, and never while you are still typing (RFC-067
  §3.1: a draft is cached alongside the document's revision and does not
  trigger a re-parse). Measured on a release build, 374 KB JSON / 8000 array
  items: committing keeps costing a real parse (`focus()` ~2.6 ms), but
  reading structure repeatedly at an unchanged revision — what typing in the
  focused-content editor now does — dropped from ~21 ms to ~4.7 ms per
  keystroke, and the Document Map's own rebuild from ~18 ms to ~9 ms per
  render. At 4 MB (roughly 10x this fixture) those numbers scale
  proportionally with parse cost, so the committed-edit and undo/redo cases
  remain full re-parses and are not yet incremental.

- **Typing in a very large text area costs a little more on every keystroke.**
  A text area sends its whole text to the application on each keystroke, so the
  cost grows with the size of the text you are editing (the section, or the
  plain file text), not with the size of the file. omriss also checks that each
  keystroke arrived (see below); on a release build that check measured about
  +15 ms per keystroke at 1 MB, +47 ms at 5 MB and +77 ms at 10 MB, on top of
  the cost of sending the text. Small and ordinary sections do not notice it.
  A cheaper editor for very large text is planned.
- **"Your latest typing has not reached omriss".** In 0.17.0 and earlier, typing
  in a text area of more than about 620 KB (less on Windows) was silently
  lost: the text showed, Save wrote the old text and said "Saved". 0.18.0 fixes
  that, and does not rely on the fix alone: omriss checks that what you type
  reaches it. If something ever keeps typing from arriving, omriss reads it
  back and keeps it; if it cannot, **nothing is saved**, a message at the top of the Writing Area says
  so, and the box still holds your text. Select it (Ctrl+A) and copy it
  (Ctrl+C) before you leave. omriss never shows "Saved", or hides "Unsaved
  changes", while typing is not in the file.

---

## What Is Not Limited

- Your source file is **never silently modified** by omriss, in any supported
  format. If you open a file, navigate around, and close without saving, the
  file is unchanged.
- Committed edits rewrite **only the part you edited**. Formatting, ordering,
  indentation, and line endings everywhere else survive a save untouched — this
  holds for JSON exactly as it does for Markdown.
- All structural operations (move in/out, move up/down, add, delete, join)
  are **undoable** via Ctrl+Z.
- Saved files are **standard UTF-8** in their original format. They open
  correctly in any text editor, with no omriss-specific metadata.
