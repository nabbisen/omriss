# Changelog

All notable changes to this project are documented in this file. The format
follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the
project adheres to [Semantic Versioning](https://semver.org/).

## [Unreleased]

### Added

- **Drag and drop on the Document Map** (RFC-092). Drag a section's row and drop it before, after or inside
  another row. Its level follows from where it lands, and its subsections move with it. Before you let go, the
  place under the pointer says whether a drop there will be made, and why not when it will not. A drop that
  would change how the document reads is refused, and nothing is written. One drop is one undo step. Esc, or
  letting go outside the Document Map, cancels; a press that does not move is still a click. Markdown only. The
  row menu's moves remain the way to do the same with the keyboard.

### Changed

- **Saving no longer holds the window** (RFC-093). The file is written in the background, and the window goes on
  drawing and answering. "Saving…" appears if a save takes longer than a quarter of a second. "Saved" is said
  only for the text that reached the disk: anything typed during the save stays unsaved. A save asked for during
  another runs after it, and closing the window during a save waits for it, so the file is never half written.
  Changing a setting (the text size, the colors, the language, hiding the Document Map) no longer holds the window
  either, and the window's own size and place are still written when it closes.

## [0.19.0] - 2026-12-26

### Added

- **Keys for the parts of the window and the text size** (RFC-081 §12.1, 0.19.0 item 11, PR 3). **F1** opens Quick
  Actions at the keys that work where you are. **F6** and **Shift+F6** go to the next and the previous part of the
  window: the toolbar, the Document Map (when it is shown), the Writing Area, the preview (when it is open), and
  round. **F9** shows or hides the Document Map (hiding it from inside it puts the keyboard in the Writing Area).
  **Ctrl+,** opens Settings. **Ctrl++** (also **Ctrl+=**), **Ctrl+-** and **Ctrl+0** make the text larger, smaller
  and normal, one of the sizes Settings offers at a time; each press says the size, and past the largest or the
  smallest it says so. A key that prints a sign is matched by the sign it prints, with or without Shift, on any
  layout (on a French keyboard Ctrl+0 is the 0 key, which prints *à*). Quick Actions has three new actions without
  keys: **Go to the toolbar**, **Go to the Document Map** (it shows a hidden map first) and **Go to the Writing Area**.
  In the overview the keyboard goes with the highlight, and **Space** on a card opens it. A key the Document Map's
  tree acts on no longer also reaches the application (Esc used to also go up one level; Alt+← is Back, not the
  tree's).

### Changed

- **In the Flatpak** (RFC-074 §8, §16; the Flatpak is prepared and is not on Flathub yet, and it needs Flatpak 1.16.0 or later): a recent file that was opened through the system's file portal is kept in
  Open recent when it cannot be reached at the next start, and choosing it says "omriss can no longer reach this
  file. If it still exists, open it with Open, and omriss can read it again." The footer and Open recent show such a
  file by its name alone (its path is made by the system and means nothing). The preview does not offer to load
  remote images, because this build has no network: it says so, with how many images are not shown. `PRIVACY.md`
  says which build does what.
- **The words of an empty field stay in sight** (RFC-079 §10, §11). The Search box is named by the panel's heading,
  and the title field of the dialog that adds or renames a section shows its name above the field. A section with
  nothing in it but the blank line before the next heading shows "Write the body of this section…" in the field,
  in the interface's font and in grey so that it is not taken for your text, until you type; the line "Start
  writing here…" above it follows the same rule. A screen reader reads each field's name once, in the language of
  the interface, as before. In Japanese, "omriss" now has a space on each side wherever it stands in a sentence.
- **Alt+← and Alt+→ are Back and Forward everywhere, and no longer the Document Map's tree's** (RFC-081 §3.6, 0.19.0 item
  11). If you used Alt+arrows in the tree (to fold or move through the rows), use the arrows alone: ← → fold and
  unfold, ↑ ↓ move. With Alt held, the keys now go to the application, which goes Back to the section you were in
  or Forward again, from the map as from anywhere.
- **Quick Actions' "Keys here" lists where you were** (RFC-081 §13): the keys of the part of the window the keyboard
  was in when you opened it (the Writing Area, the Document Map, the overview, the plain file text), not of
  everything on the screen. In the toolbar and the preview it lists the keys that work everywhere. The sentence about
  Undo now says what the program does: Undo takes back the typing not yet applied, as one step, and Redo brings it back.
- **A message that waits for you is not replaced** (RFC-080 §5.4.8, RFC-081 §13): a save that failed or could not be
  confirmed stays on the status line, with its Dismiss button, while the messages of the keys (nowhere to go back to,
  nothing to undo, the text size) appear on a line beside it.
- **No key acts while the Document Map's row menu is open** (RFC-081 §13): F9, F1, Ctrl+, and the others used to
  work through it, hiding the map under the menu or opening a dialog over it. Esc closes the menu; the other keys wait.
- **The Writing Area is 「編集エリア」 in Japanese, everywhere** (RFC-080 §13). It had three names (ライティングエリア,
  書くための領域, 書く場所). The note in Settings now reads 「ここで選んだ内容は、すぐに反映され、保存されます。」
- **Pictures beside the words of the buttons** (RFC-080 §5.4a, 0.19.0 item 10, PR 6). Open, Save, Undo, Redo,
  Search, Settings, Up one level, Preview, Plain File Text, the Document Map's hide and show, the three buttons that
  add a section, and the row menu's Move up, Move down, Move inside, Move out, Rename and Delete have **a small
  picture before their word**; Quick Actions shows the same pictures in its rows. **The word is the name** (the
  picture is hidden from a screen reader) and a picture is never alone. A button with no familiar picture has none
  (**Open recent**, **Save As**, **Back**, **Forward**, **Quick Actions**, **Join with previous** and the rest). They
  are Microsoft's **Fluent UI System Icons** (Regular, MIT), vendored as SVG and listed in
  `THIRD-PARTY-LICENSES.md`, drawn in the word's own color (so they follow every palette and Windows' contrast
  themes) and sized with the text. **Changed:** the Unicode signs used before (⌕ ⚙ ☰ ↑ « » ←) are gone, because how
  they looked depended on the fonts installed; Quick Actions' button no longer has the ☰; the preview's way back is
  the word **Source**; on a very short line the Up button keeps its word and loses its picture.
- **Quick Actions is the help utility** (RFC-081 §3.3, §3.3a, 0.19.0 item 11, PR 2). The toolbar has a **Quick
  Actions** button with its word, beside Settings, and the welcome page says which key finds any action ("…or press
  Ctrl+P to find any action"). Every action in the list has **a line saying what it does** and its keys. An action
  that cannot run now is **listed, dimmed, with the reason** ("Open a file first.", "There is nothing to undo
  yet."); the reason comes from the same check that refuses the action, so the list and the key cannot disagree. The
  search finds an action by its name, by what it does, or by its key (typing `ctrl+s` finds Save). With nothing
  typed, the actions are grouped by area, with **Keys here** (the keys that work where you were, and what Undo does
  with typing not yet applied), and a footer that says its own keys. **All keyboard shortcuts** is a new action that
  lists every key by where it works. The toolbar's buttons carry their keys for screen readers
  (`aria-keyshortcuts`, from the same table). **Changed:** the Preview now says it needs a section open (it used to
  turn on out of sight in the overview); a refused action says why on the status line.
- **Clearer text and controls** (RFC-080 §5.4, 0.19.0 item 10, PR 5). **The unsaved marker is a word**, not only a
  dot: the toolbar says "Unsaved", and a draft the section does not hold yet says "Edits not applied yet" (the two
  are named differently). **Search and "Up one level" say their names** beside their icons (a tooltip is never the
  only place a name appears). **Nothing informational is italic, in capitals or centered**, and **nothing is below
  0.875 of the base size** (the smallest text was 10 px; it is 13 px now). **Grey is for de-emphasis only**: status
  text, labels, hints and every control's name use the full text color; the places that stay grey are named in a test.
  **Every control is a target of at least 32 px at the normal text size** (it grows with the text size, to 44 px and
  more from about 137 %), and the layout check holds every view to it. **A failed save, a refused edit, a save the
  disk did not confirm and the outline warning stay until they are dismissed or acted on**: each has a Dismiss button.
  **The word "zoom" is used for nothing** in either language or in the docs: Enter opens a section, Esc goes up one
  level, and size is "Text size".
- **Font for writing and line spacing** (RFC-080 §5.1, §5.5, 0.19.0 item 10, PR 4). Settings has a **Display**
  disclosure (closed until opened; it says how many of its settings are changed) with the font for writing
  (Sans-serif, Serif, Monospace; system fonts, none bundled; each name written in its own font) and the line
  spacing (Normal, Relaxed ×1.25, Loose ×1.5; each shown as lines at that spacing, in the font chosen). They
  reach the Writing Area, the plain file text and the raw editors, scale with the text size, and are in the
  page's head, so a window never shows the writing in another font first. Monospace and Normal are what was
  always drawn, so nothing changes until a choice is made. A Reset puts them back and its Undo brings them
  back. Stored as `writing_font` and `line_spacing`; a name this build does not have is a wrong value, named,
  and kept as written.
- **Colors** (RFC-080 §11, 0.19.0 item 10, PR 3). Settings has a **Colors** choice, always visible, each choice
  written in its own colors: *Same as my computer* (it says which it is now, "currently: Dark"), *Light*,
  *Dark*, and two new palettes, *Light, high contrast* and *Dark, high contrast*, whose text, accent and
  danger colors are at least **7:1** against their backgrounds (Light and Dark are as they were). A palette is a
  set of tokens in the style sheet, and a test reads each as data: 4.5:1 (7:1 for the high-contrast ones) for
  every text pair, 3:1 for the focus ring, a field's edge and an icon. The keyboard focus is now a 3 px line
  with a second contrasting line inside it, so it shows on any background, and a field's edge is its own token
  (3:1; it was a faint border). Under a Windows contrast theme the page draws no color of its own: the
  forced-colors block says only system colors, and a Windows check holds every computed color to that under
  each of the four classic themes. The choice is in the page's head, so a window never shows the other
  palette first. **Known, for PR 5 (RFC-080 §5.4.5, the grey audit):** in Light and Dark, muted and accent text
  on a selected row's tint is below 4.5:1; the contrast test lists these and fails if the list grows.
- **Text size** (RFC-080 §11, 0.19.0 item 10, PR 2). Settings has a **Text size** choice, always visible: Normal
  (100%), Large (125%) and Extra large (150%), each written at its own size. It scales the root, so text,
  buttons and the spaces between them grow together, and a scrolled pane stays at the same place in its text.
  It is in the page's head, so a window never shows 100% before the size it was left at. Only sizes the layout
  check passes at are offered: **175% and 200% are held back** (the two-pane layout at those sizes is
  RFC-080 §5.6, 0.20.0) and are in the Known Limitations. **Fixed in passing:** a button had a size of its own
  from the browser, which no text size moved; it is said in `rem` now (the same 13.3 px at 100%). `font_size`,
  which nothing read, is no longer a setting; an old file keeps it as an unknown key. A Reset puts the size
  back to normal and its Undo brings it back.
- **Open recent** (RFC-083 §15 item 6, 0.19.0 item 9). A toolbar button beside Open, and *Open recent…* in
  Quick Actions, open one list of the recent files, newest first, each with its name and its folder, while a
  document is open too (the start screen's list is as it was). Choosing a file opens it the way Open does,
  after asking about unsaved changes; a file that is gone gives the ordinary open failure. With nothing in
  the list it says "No recent files."; with remembering off it says recent files are not remembered and
  leads to the switch in Settings. The start screen's "Recent Files" title is now in both languages (it was
  English only).
- **The window's size and whether it is maximized are remembered** (RFC-083 §15 item 7; GitHub #10). Written
  when the window is closed and after a resize settles, never for a window left as it was, and held to the
  monitor it opens on. Its position is not kept.
- **Settings is a dialog** (RFC-083 §15, 0.19.0 item 9). The gear and its popover are gone. A **Settings**
  button on the toolbar, and *Settings* in Quick Actions, open a dialog where each choice is used and
  saved at once, Esc closes it, and the focus goes back to what opened it.
  - **Language** is always visible, each language named in itself, with "Same as my computer (currently:
    English)".
  - **Line wrapping** is now a setting that does something: off, a long line stays on one line and the field
    scrolls sideways (the Writing Area, the plain file text and a JSON or TOML value). **The plain file text
    now wraps by default**; it used to scroll sideways.
  - **Recent files**: "Remember recently opened files" (on by default). Turning it off **also clears the
    list**, after asking and saying how many files it will forget; while it is off no path is recorded and no
    list is written. "Clear the list" asks once. `SECURITY.md` and `PRIVACY.md` say so.
  - **Reset to defaults** names the settings it will change, asks once, and never clears the list. After a
    clear, a turn-off or a reset the dialog offers **Undo** (the last of these, until another choice or the
    dialog closes).
  - A part of the dialog left open stays open, and says "N changed" when a setting inside it is not at its
    default.
- **A level change or a move is made only if the headings and the link destinations come out as
  intended** (RFC-078). omriss reads the result before it writes it. After a level change the document
  must have the same headings, with the same titles, each at the level it had (the section and what is
  under it moved by exactly one) and **each in the list item or quote it was in**. After a level change
  or a move, every link reference label must lead where it led. Nothing else about the text is
  compared, and a link's hover title is not either. Otherwise the change is refused: "That change would
  make omriss read part of your document differently, so it was not made. Your document is as it was."
  (English and Japanese).
  - Before, demoting an underlined heading could write a `---` that closed a YAML metadata block opened
    by an earlier `---`, and the heading, with the text between, left the outline: `# A`, a `---` line,
    a word, then `Title` over `===`.
  - Before, **moving a section could send every `[x]` in the file somewhere else**: where `[x]: …` is
    written twice the first one wins, and moving a section up or down, or out to the end of its parent,
    could put the second one first.
  - The open row menu of the Map runs the change it offers (move up, move down, in, out), so a button
    that is enabled is a change that is made. A menu whose section is gone closes.
- **Moving a section out no longer takes the next heading out of its quote or list.** A section's text
  runs up to the next heading's `#`, after that heading's `> ` or `- `, so moving a section to the end
  of its parent carried that prefix along: with `# P`, `## C`, a line of text and then `> ## D`,
  promoting `C` left `D` outside its quote and an empty `>` behind. That is now refused, with the
  list-or-quote words, when the heading that follows the section or the one that follows its parent is
  in a quote or a list item.
- **Underlined headings in files with old-Mac line endings** (a lone CR between lines) are now changed
  like the others; they were refused with the list-or-quote message, which was false.
- **A heading inside a list item or a quote is changed where it stands, or not at all.** Moving a
  section *out* sends it to the end of its parent, which would take its text out of the list item or
  quote it is in: that is refused, with the list-or-quote words, for `#` headings as well (before, the
  text left the list). Where the section does not move, its level still changes in place.
- **The Document Map's row menu offers exactly what will be done.** It offered "move in" on a section
  with a level-6 heading under it, and on one whose child was an underlined heading in a quote;
  choosing it was refused. The rows now ask the operation's own preflight, over the section and
  everything under it, and the row menu you open runs the whole operation on the document as it is,
  once per change to the document, so a button that is enabled is a change that is made. What is
  refused says why, in its own words: the level limit, the list-or-quote reason, and "would make omriss
  read part of your document differently" (English and Japanese). The menu is drawn from the document
  as it is now, not as it was when the menu opened. Asking for every row of a long document is linear
  in its size.
- **Search only opens.** Ctrl+F, "Search" in Quick Actions and the toolbar's Search button open the
  search panel and put the cursor in its field; chosen again, they bring the cursor back to the field.
  None of them closes the panel: Esc does. Before, Ctrl+F and Quick Actions closed it, which made
  "Search" look as if it had done nothing.
- **An input method's Enter and Esc no longer confirm or cancel the section-title dialog.** In
  Japanese, the Enter that confirms a conversion submitted the dialog, and the Esc that cancels one
  closed it. One check, used by every field, now leaves those keys to the input method.
- **"Up one level" in Quick Actions says what it did.** In the plain file text it leaves it, as Esc does;
  in the overview, where there is no level above, the status line says so instead of nothing happening.
- **Keys that print a punctuation mark or a digit are no longer shortcuts.** On a Dvorak keyboard,
  Ctrl+; undid, and on Colemak and Workman a punctuation key opened Quick Actions: bindings no one chose.

- **Shortcuts follow the letter printed on the key.** Ctrl+Z, Ctrl+Y, Ctrl+S, Ctrl+O, Ctrl+F and
  Ctrl+P now work on the key that has that letter on it, whatever your keyboard: on a German
  (QWERTZ) keyboard, Z undoes and Y redoes; on a French (AZERTY) one, Z undoes. Before, they were
  on the same *place* as on a US keyboard, so on those keyboards Ctrl+Z was the key labelled Y. If
  your layout has no Latin letters (Russian, Arabic), the shortcuts stay on the US positions. Nothing
  changes on a US or Japanese keyboard. No shortcut is taken while an input method is composing:
  its Enter, Esc and Ctrl+Z are the input method's.
- **Every command in Quick Actions works.** Back, Forward and Parent (up one level) were listed and
  did nothing when chosen; they now do what their keys do. Quick Actions no longer lists itself.
  The keys, Quick Actions and the toolbar run every command through one function, and the key shown
  beside a command is read from the same table the keys use (⌘ instead of Ctrl on macOS). The
  toolbar's Back and Forward now also say so in the status bar when the place they would go to is
  gone, as the keys did.
- **Your settings are not lost silently.** Before, one wrong value in omriss's settings file reset
  every setting, and the next ordinary thing you did (opening a document, hiding the Document Map)
  wrote the starting settings over the file, so they were gone and nothing said so. Now a wrong
  value is not used and every other setting is kept; the wrong value, and settings from a newer
  omriss that this version does not know, stay in the file as written until you change that setting
  yourself; a file that is not settings at all is moved aside as `settings.toml.bak` with your old
  text exactly (it replaces the backup an earlier run made; a second one in the same run is kept as
  `settings.toml.bak.2`, and so on); and a file that cannot be read or moved is left alone, what you
  change is used, and it is written by the first change that finds the file readable again (a
  brief lock by a scanner or a sync program does not stop saving until you restart). If omriss
  could not use the file when it started, it says, once it can, that your other settings are used
  the next time it starts: the language and the window do not change under you. In each case
  omriss tells you, in words, in a notice under the toolbar that stays until you dismiss it, in
  English and Japanese; a notice goes when it stops being true. The file is changed through one
  place, which reads it again just before each write and edits only the value that changed, so
  your comments and line order stay, a file is written with the first line ending it has, and two
  omriss windows keep each other's settings, even when one of them could not write for a while,
  except changes made at the same instant: the file is not locked.
- **The language you choose is remembered.** Choosing English or Japanese from the toolbar is kept
  for the next start. If you have never chosen, omriss follows your computer as before.
- **Remote images in the preview wait until you ask.** An image from a web address
  (`http:`, `https:`, or written `//host/…`) used to be loaded the moment you opened the
  preview, which told its server your address and that you had opened the document. Now each
  one is a box that says "Remote image not loaded", with the image's description and its address
  as text, and a notice at the top of the preview says how many are waiting and offers **Load
  remote images**. Press it and the document is shown as written. The choice is for the document
  you have open, for this session only: it is not saved, and opening the document again starts
  with the images waiting. Images beside your document (a relative path) and links are not
  affected. PRIVACY.md §4 describes it. (Also, `//host/x.png` and `\\host\x.png` are now treated
  as remote like `https:`; before, the preview let them through unchecked.)
- **An image's description is its own text now.** In the preview, `![the description](picture.png)`
  used to put the description's text beside the picture and its optional title in the image's
  description. The text inside the brackets is now the description, and the title stays a title.
- **The file dialog is `rfd` 0.18** (it was 0.15). On Linux it asks the desktop's file-chooser
  portal, and if that is not there it runs `zenity` if it is installed. If neither is there, the
  dialog cannot open, and omriss now says so in the status line, in English and Japanese: no
  file was opened, or, for Save As, nothing was saved and your text is still here. (Before,
  nothing happened and nothing was said.) A dialog you cancel still says nothing. Open, Save As
  and Cancel work as they did. Three warnings about unmaintained libraries (`zbus` and two more)
  are gone from the build, and 386 lines of notices with them.
- The published libraries `omriss-core` and `omriss-ui` still build with Rust 1.88, and a check
  on every change now builds them with exactly that version. The `omriss` program itself needs
  Rust 1.92 to build.

### Fixed

- **A long value in a JSON file no longer makes the writing area wider than the window.** A value
  with no spaces in it, such as a web address, pushed the editing area sideways and cut off the
  heading above it. It wraps now.
- **A name or a folder that is cut off can be read in full** by pointing at it: a subsection's card in
  the writing area, and the folder of the open file in the status bar.
- **The window says which language its interface is in, and which way it is written** (RFC-079).
  Screen readers and fonts take their cue from it. Until now omriss said nothing, so a screen reader
  could read the Japanese interface with an English voice.
  - **Your own text says it is of no known language.** omriss does not guess what language a file is
    in, so your titles and text, the file's name and its folders, and the plain text of the file are
    marked as such (`lang=""`) instead of taking the interface's. In a Japanese interface, English text
    is no longer read with a Japanese voice, and Chinese or Korean text no longer takes Japanese letter
    forms.
  - **Every size in the interface follows the text size** except lines, corners and the two hairline
    separators, which stay one pixel. A test reads the style sheet for it.
- **A section action from the Document Map that omriss refused could leave the writing area
  showing another section's text.** The Document Map's row menu first moves to its section, then
  does the action. When the action was refused (a level that cannot go further, a join with
  nothing to join), omriss moved to the section but kept the text of the one you were in, under
  the other's heading, and what you typed next would have gone into the wrong section. Now,
  refused or not, the writing area shows the section omriss is on, and the status bar says the
  change was not made and why (English and Japanese). This could happen in 0.18.0.
- **The row menu no longer acts on a section it cannot find, or on one whose place in the list has
  changed.** If the section the menu was opened on is gone, nothing is done (the action used to run on
  the section you were reading) and the status bar says so. The same when what you had typed was
  saved first and added a heading before the section: the section is found again by where its heading
  is (the saved text moved it), and the action is done to it, not to the section that now has its
  place in the list. If what you typed removed the heading itself (a code fence that swallows it), the
  menu is not opened, nothing is done and the status bar says the section is gone. The same holds for
  a click on a row, on a card, or on a crumb, and for the row that is marked as selected. This holds
  for Rename and Delete too. A row menu also closes when you go
  to another section (Back, a breadcrumb, a card, a search result) while it is open. When a change is
  refused, the words say "This heading, or one under it" where a heading under it is the cause (the
  level limit, a list or a quote); and when a later change is done, the earlier refusal's words leave
  the status bar.
- **Back and Forward, the rows of the Map and a JSON value are found by where they are, not by their
  number in the list.** After a change that added or removed something before them, Back or Forward
  could open a neighbour, and after ⋯ saved a typed heading the Map kept showing the old list. A history
  entry whose section cannot be found again is dropped: this includes the sections that a move or a
  level change rewrote. In the plain file text, a section typed before another, or one deleted before
  it, no longer confuses which row is which.
- **Keys typed at the very moment a typed heading was saved are written once, where you typed them.**
  The section had just been split in two, and the text box still held both: the next save of it wrote
  the second part again. An unclosed code block typed at that moment could instead have removed the
  sections after it. Only the new keys are written now. If their place has changed by then, new text
  typed in one spot is added at the end of the section; anything else (a deletion, a replacement,
  typing in two spots) is not made. The status bar says which (English and Japanese).
- **After Move up, Move down, Move inside previous section or Move out, and after Undo or Redo of
  one, omriss stays on the section you moved.** The writing area showed whichever section had taken
  its old place, or none, and in the Map's row menu the keyboard went back to that section's ⋯. Both
  now stay with the moved section. Undo and Redo do the same: if you were on that section, you still
  are. Promote and Demote do the same, and so does **Back** after a move: it opens the section the history
  entry named, where it used to open nothing.
- **A check that omriss's reading of the text box had not finished could leave a script waiting in
  the window.** When the writing area was closed while omriss was reading the text box back, the
  page script that had answered kept waiting for omriss to say it had the answer, and never ended.
  It is now told in every case. Nothing you typed was affected. This could happen in 0.18.0.
- `serde` is 1.0.230: its authors withdrew 1.0.229 from crates.io.
- `serde_json` is 1.0.157 (it was 1.0.154), for two advisories published on 2026-12-06
  (RUSTSEC-2026-0649, RUSTSEC-2026-0650). omriss reads your JSON files with its own scanner, not
  with `serde_json`; the library is used for the messages between the window's page and the
  program.

## [0.18.1] - 2026-12-07

### Fixed

- **Typing could lose letters, or put them in the wrong place.** On a busy or slow
  computer, or in a long text, omriss could write the text as it was a moment
  earlier back into the box while you were still typing. The newest letter
  disappeared and the cursor jumped to the end, so what you typed next landed there.
  It could happen at an ordinary typing speed, and also when you pressed Ctrl+S or
  Ctrl+Z and went straight on typing. The box and the file then agreed, so omriss
  showed "Saved". This happened in 0.17.0 and 0.18.0, in the writing area and also
  in smaller boxes such as Search. If you wrote with one of them, it is worth reading
  through what you typed, and looking at the end of those sections for words that
  belong earlier.
  A box now keeps its own text while you type in it, and omriss writes into it only
  when the text changes for another reason: you open something else, undo, redo or
  reload. It also never writes over typing it has not yet received. If you type at
  the very moment you open something else, your typing stays in the place where you
  typed it. If you type at the very moment of an undo, a redo, a reload, a change to
  the sections, or opening another document, omriss keeps your typing, does not do
  that action, and says so in the status bar: you can do it again.
  One case is different, on Linux: a word you are still composing with an input method
  (Japanese, for example) at that very moment goes into the place you opened. It is on
  screen there. In a section's text or a JSON text value, Ctrl+Z takes it back; if you
  typed on there without saving, the same Ctrl+Z takes that typing back too, and Ctrl+Y
  brings both back. Where the word makes the value invalid (a JSON number, or a part of
  a JSON file shown as text), omriss says so and does not write it to the file, and
  Ctrl+Z does nothing there: delete the word.
  `omriss-core` is unchanged.
- **omriss could say your typing had not reached it when it had.** When something
  typed in a text box does not arrive, omriss reads the box back. The result of that
  reading could be thrown away before omriss had taken it, and omriss then said your
  latest typing had not reached it, and did not save, although the reading had
  worked. This could happen in 0.18.0.

### Added

- **A heading underlined with `===` or `---` can be moved out and in** (RFC-078). Before, the
  Document Map offered a section whose heading was underlined, and choosing to move it out or in
  said it could not. Now the underline changes: `---` (level 2) becomes `===` (level 1) when you
  move the section out, and back when you move it in. Only the underline's character changes: its
  length, its indent, any spaces after it and the line ending (Windows or Unix) stay as they were,
  and the title line is not touched, whatever it says (a title that starts with `#` stays as typed).
  The sections under it move with it as before. Such headings have only two levels, so a level-2
  heading cannot be moved *in* to level 3, nor a section with a level-2 underlined heading under it
  moved in; omriss does not turn the heading into a `#` heading for you. The Document Map says why
  the button is off: "Headings underlined with === or --- have only two levels. Going further would
  rewrite this heading in # style, so omriss leaves it as you wrote it. To change it, edit it in the
  plain file text." (English and Japanese). An underlined heading inside a list or a quote is still
  not changed, as before. `omriss-core` changes: `StructuralEditError::SetextHasTwoLevels`,
  `CapabilityReason::SetextTwoLevels`, and `markdown_node_capabilities` now takes the document's
  source.
- **The licences of what omriss is built from now come with it.**
  `THIRD-PARTY-LICENSES.md` holds the licence texts of the Rust crates in a build of
  omriss and of the Rust standard library. The Linux tarball and the Windows package carry it,
  together with `COPYRIGHT-library.html`, Rust's own list of notices for its standard
  library. Where that list leaves out something the standard library is built from,
  `THIRD-PARTY-LICENSES.md` quotes its licence file. The Windows package now carries omriss's own `LICENSE` too, which it did not
  before.

## [0.18.0] - 2026-12-04

### Added

- **You can hide the Document Map** (RFC-087), to give the writing the window.
  **« Hide** at the top of the map hides it, and a **» Map** strip at the left
  edge, all of it one button, brings it back. The same commands, **Hide Document
  Map** and **Show Document Map**, are in Quick Actions; there is no shortcut
  yet. Only the map is hidden: Save, Undo, the unsaved-changes notice and the
  status bar stay. While it is hidden the writing column stops growing at a
  readable width on a wide window. omriss remembers the choice. A settings file
  from an earlier version loads with the map shown. While the map is hidden, plain
  file text shows the map's sentence about why a file's structure cannot be shown.
  English and Japanese. In a
  narrow window the header now takes a second row rather than breaking its words
  or leaving buttons off the screen. `omriss-core` is unchanged.
- **The plain file text view is editable** (RFC-076). omriss is an editor, and
  its known-limitations page had said since v0.3.0 that you could not type in
  the plain file text. The view still opens read-only; **Edit** makes it a text
  area (for text up to 1 MB: see *Very large files* below). Your changes apply as one undo step when you save, leave the view or
  click away, replacing only the bytes you changed — a file you view and save
  untouched stays byte-identical, line endings included. Focus then returns to
  the whole-document outline (omriss never guesses which section you were in),
  and the structure notice reports any headings you added or removed. Entering
  and leaving the view commit or block on a pending edit like every other
  navigation; a stale edit is refused, not merged. `omriss-core` is unchanged.
- **A notice when an edit changes the document's structure** (RFC-071; RFC-004
  promised it in v0.1.0). Typing `<!--` and committing, or moving a section
  whose text carries an unclosed `<!--`, `<?`, `<script>`, `<!DOCTYPE` or
  `<![CDATA[`, can turn headings elsewhere into inert text; typing `# Foo`
  adds one. The bytes are never altered, but a section you did not touch could
  quietly vanish from the Document Map. omriss now shows a notice above the
  status bar — how many sections appeared or disappeared, the usual cause, and
  that Ctrl+Z undoes it. It compares the outline with what the operation
  *intended*, so adding, deleting, renaming, joining and ordinary edits stay
  silent. English and Japanese. `omriss-core` still accepts every edit.
- `omriss_ui::i18n::t_args`: catalog messages can carry named `{placeholders}`
  (RFC-073 §4.1), with a test that every key has the same placeholder set in
  English and Japanese. `t` is unchanged.

- **`omriss-core` exports its line-ending rule** (RFC-084): `normalize_to_lf`
  (text with every CRLF and lone CR as LF) and `document_newline` (the newline a
  document's own text uses). Every edit in core and in the application uses this
  one rule.
- **`DocumentFormatAdapter::own_text`, and `OwnText`** (RFC-085): what a node says
  itself — a Markdown section's body, a JSON value (decoded), nothing for a JSON
  group or list, the whole region for plain text — read from the node. The method
  is required: **an adapter written outside omriss must implement it** (return
  `None` for a format with no text of its own). The panes' search and statistics use
  it, so on a 374 KiB JSON file a search takes about 2 ms instead of about 95 ms.
- **Linux: a release tarball with its checksum** (RFC-072). Every GitHub Release now carries
  `omriss-X.Y.Z-x86_64-unknown-linux-gnu.tar.gz` and a `.sha256` beside it, which
  `sha256sum -c` verifies — the line in the README that told you to check a
  checksum had nothing to check against until now. The tarball holds the binary, a
  desktop entry, an icon and the AppStream metadata that software centres read.
  omriss installs none of them itself, so unpacking the tarball changes nothing on your
  system. **A desktop entry installed from it (or by a package that installs it, such as
  the planned Flatpak) registers omriss for Markdown only, as an option in "Open With",
  and never sets itself as the default; it does not register for JSON at all.** But a
  desktop where you have never chosen a Markdown editor opens `.md` files with the
  first registered one in alphabetical order, which can be omriss; a default you
  chose before is never changed. How to choose another is in Known Limitations. The
  release process, the checksum and the owner's steps are in `RELEASE_CHECKLIST.md`.
  Nothing in the application changed.

### Changed

- **A choice that can lose text is drawn as a danger button, never as the main one**
  (RFC-068). In *File Changed on Disk* the filled blue button was **Overwrite**, the one
  choice Undo cannot repair, and in *Unsaved Changes* **Discard** was a plain button
  beside a filled **Save**. Overwrite and Discard now have the red danger style, as
  Delete already had, and a test over every dialog fails if a choice that loses text is
  ever primary again. Focus still starts on Cancel. Opening a file also no longer holds
  its bytes twice while it reads: the text is made from the buffer that was read, so a
  100 MB file needs 100 MB less at that moment (the overall peak is set later and is
  unchanged).
- **The Dioxus components moved into a new crate, `omriss-components`**
  (RFC-075). The 23 component files and `draft_sync` left `crates/app`; the
  desktop host keeps `main`, the shell wiring, file I/O, settings and the
  command line. No behaviour changed. The crate is not published and is a
  default workspace member, so `cargo test` now builds it, and it builds for
  `wasm32-unknown-unknown`, which makes a non-desktop host possible. `omriss-ui`
  is unchanged and still depends only on `omriss-core`.

### Security

- **The dependencies and their licences are checked with `cargo-audit` and `cargo-deny`**
  (RFC-089). Neither tool ran before this release, and `cargo audit` found **14 known
  vulnerabilities and 13 warnings** in the lockfile, nearly all in transitive dependencies
  (TLS, cookies, URL and XML parsing, a time library, the browser opener) and two in the
  Markdown parser omriss uses directly, both about its wikilink option, which omriss does
  not enable. The lockfile is
  updated, except for Dioxus, which stays at 0.7.9 because the vendored interpreter is
  tied to it, and **`cargo audit` now reports no vulnerability**. The eight warnings that
  remain are in crates reached through the Dioxus desktop host or the file dialog, and each
  is recorded in `deny.toml` with the reason it does not reach omriss's behaviour. A new
  advisory turns CI red the next time it runs, which is every push and once a week.
  **Licences:** omriss stays Apache-2.0; permissive licences and MPL-2.0 are allowed;
  GPL, LGPL and AGPL never are, and a check fails if one is added to the list. The policy
  covers the Rust crates, not the platform's own libraries (WebKitGTK and GTK are LGPL on
  Linux). Third-party licence notices in the shipped binaries are not generated yet. See
  `SECURITY.md`. No behaviour of omriss changed.

### Fixed

- **Ctrl+Z could leave a wrong value, and a save wrote it.** In 0.17.0 and
  earlier on Windows, Ctrl+Z after an edit could leave a different value in the
  box than the one undone (`2` where `1.50` had been), and a later save wrote it.
  The window's own text undo ran after omriss's; it no longer runs at all.
- **Ctrl+Z no longer reaches the document from the Search box or a dialog.**
  Typing there and pressing Ctrl+Z undid your last edit to the file.
- **Ctrl+Z with typing not yet saved** now takes the typing back, and Ctrl+Y
  brings it back. Before, omriss only said "Unsaved changes". The toolbar's
  **Undo** button does the same, and after clicking it Ctrl+Y redoes.
- **Undo and Redo in Quick Actions did nothing.** They now work.
- **Shortcuts could go quiet after a toolbar button greyed itself out.** Taking
  the last step with Undo, Redo, Back or Forward left the keyboard nowhere until
  you clicked something. It now returns to the text.
- **"Add section" could add a section that never appeared.** In a file ending
  inside an unclosed code block, comment or HTML block, 0.17.0 wrote the heading
  into that block and reported success. omriss now adds nothing and says why.
- **Search no longer stays open on the previous document.** Its results could
  open a different section of the new one. The panel now closes when you open,
  create or reload a document, and reopening it runs your last search again.
- **A document opens with its first section unfolded in the Document Map.** A
  paper with one title showed only the title, with Abstract and the rest hidden
  under it.
- **Pressing Enter on a button in the overview no longer also opens a card**
  (RFC-087 §9). Enter on Search, say, opened Search and also the selected
  section. The overview's Enter, ↑ and ↓ now act only on a card, or when the
  keyboard is on no control.
- **Names in the Document Map line up** (RFC-087 §8). A section with nothing
  under it started its name further left than its neighbours with an arrow.
- **Very large files: a ceiling on size, a ceiling on structure, a limit on editing**
  (RFC-068 §11–§14). omriss had none, and a file of tiny JSON values could fill memory
  (about 700 bytes a value, so about 40× the file) while a very large text area got slower with
  every keystroke the larger it was. Now: **a file above 100 MB is not opened**, found from its length
  before a byte is read, by every way in (Open, recent files, the command line, Reload), with
  words in English and Japanese and the file untouched; **a JSON file with more than
  1,000,000 values opens in plain file text** (its Document Map says why and states the
  number), the scanner counting as it reads and stopping, so a 20 MB file of tiny values peaks
  at about 110 MB instead of gigabytes; and **plain file text above 1 MB is read-only**, with
  the reason where Edit would be (the largest size at which one keystroke takes 100 ms or less,
  measured: 80 ms at 1 MB, 110 ms at 2 MB, 637 ms at 10 MB); the Document Map's sentences for a
  file it cannot show say the text can be *viewed*, not "viewed and edited", above that size.
  Reading is not limited. The
  limits are constants, not settings. A cheaper editor for large text is planned (0.19.0).
  `omriss-core` gains the public constant `MAX_STRUCTURE_NODES` and a use for
  `StructureErrorKind::TooLarge`.

- **Typing in a text area of more than about 620 KB reached nothing** (RFC-088, from
  Task 030). In 0.17.0 and earlier, in a section or in a value holding more than about
  620 KB of text (less for Japanese: about 210,000 characters; less again on Windows,
  where the limit may be about 120 KB: that figure is an estimate from the browser engine's
  limits, **not yet measured on Windows**), what you typed showed in the box but never
  reached omriss. Save then wrote the old text, said "Saved", and the box was reset to
  it. **Your files were not damaged; what was typed was not saved.** The cause is in the
  Dioxus desktop event encoder, which turned each event into text with a call that fails
  above a size and drops the event without a word. omriss now carries one patched copy of
  that crate (`vendor/dioxus-interpreter-js`: the conversion is done in chunks, nothing
  else changes; CI checks that it is exactly that), and typing in text areas of 1 MB and
  5 MB reaches the file on Linux. And omriss no longer trusts the event stream alone: the page
  reports every input in a text area, in order with the event. An input that never arrived is
  noticed within a third of a second and the typed text is read back from the page and kept,
  without a word; and a Save, a navigation or a reset of the box that still finds one does not go
  ahead. Save reads the text back, keeps it and carries on; any other action says that the text was
  recovered and asks you to repeat it. If the text cannot be read back, nothing is saved, the
  status says so and tells you to copy the text, and omriss never shows "Saved" while an edit
  exists only in the box. English and Japanese. `omriss-core` is unchanged.

- **Nothing says "Saved" while something is unsaved** (RFC-088 §10). The Writing Area's
  footer said "Saved" while text you had typed was not yet in the document, and the status
  line kept saying "Saved" after you typed more. One rule now decides it for the toolbar's
  dot, the status bar and the footer: something is unsaved when the document differs from the
  file or the box holds typing that is not in the document. "Saved" is not shown while it is
  true. The same rule guards **Open** and **New**: a save that was refused no longer lets the
  open or new go on over your text. `omriss-core` is unchanged.

- **The status bar keeps the file's name when the path is long.** A long path used to take
  the status line's room (its messages were squeezed into a column a few words wide). The
  directory now gives way with an ellipsis and the file name is always whole; the whole path
  is still what a screen reader reads.

- **Another program's change to your file is found by what the file holds, and you can
  Reload it** (RFC-068; RFC-016 §4 required Reload). Before a save omriss
  compared the file's modification time with the time it had noted, so a change that kept
  the old time was overwritten without a word: `git checkout`, `rsync --times`,
  `touch -d`, or two writes in one second. It now reads the file and compares its bytes
  with those it last read or wrote (a length and a 64-bit hash; the timestamp is no
  longer consulted), and a file that was deleted or cannot be read is asked about too.
  The **File Changed on Disk** dialog gains **Reload from disk**, which replaces the
  document with the file as one undo step. **Ctrl+Z** brings your unsaved text back, and
  saving it then asks again, since that text was made from the older file. Focus starts on
  Cancel; Reload is never the default. English and Japanese. `omriss-core` is unchanged.
- **A file whose name is not valid text no longer crashes omriss at startup, and is
  saved where it was opened** (RFC-068). `omriss <file>`, and opening a file from a
  file manager, read the command line as text, which panics on a name that is not
  valid Unicode (a Linux name can hold any bytes, such as an old Latin-1 `café.md`);
  and a path that survived was carried as a `String` converted for display, so the
  file would have been saved to a *different* path than the one opened. The path is
  now the file's own bytes from the command line to the save, and text only to be
  displayed. Such a file is not added to Recent Files (the list is text); that is
  documented in Known Limitations.
- **A save the disk did not confirm is reported as saved, with a warning** (RFC-068).
  When the file is written and renamed into place but the final flush of its folder
  fails (Linux and other Unix systems), omriss marks the document saved and says, in
  English and Japanese, that the disk did not confirm it and to check the disk if it
  keeps happening. It does not call it a failed save: the new text is on disk.
- **Saving is crash-safe, keeps your file's permissions, and no longer breaks
  symbolic links** (RFC-068). The write was an atomic rename with nothing around
  it: the data was never flushed to the disk before the name changed, so a power cut
  could leave the file empty or truncated. Now the new file is flushed first and the
  folder after (on Linux and other Unix systems; Windows has no folder flush, and says so in
  *How omriss Treats Your Text*). A file you had set to `0600` stayed readable by
  others after a save, and was readable by others at a predictable path *during* it;
  it now keeps its permissions and its text is never more readable than the file was.
  Saving through a symbolic link replaced the link with a regular file, so a vault,
  a dotfiles repository or a synced folder silently stopped receiving edits; the link
  is now followed and kept. The temporary file's name used the file's stem only, so
  `notes.md` and `notes.txt` could collide, and a failed save left `.tmp.omriss`
  behind; the name is now unique, never reuses an existing file, and is removed on
  every failure. Settings were written in place, so a crash mid-write truncated them
  and the next start silently reset every preference and the recent-files list; they
  now take the same path as a document. Not carried over by a save, and now documented:
  hard links, extended attributes, and another user's ownership. Application code only;
  `omriss-core` is unchanged.
- **`omriss-core`: `Document::split_section` refuses a title `rename_section` would
  refuse, and an offset that would cut through a heading** (RFC-070). A title with a
  line break (`"Evil\n# Injected H1"` added two outline nodes) or an empty one (a
  heading line with a trailing space) now returns `StructuralEditError::InvalidTitle`,
  and the title is trimmed, as `rename_section` has always done. An offset now returns
  `InvalidSplitOffset` when it is past the end of the section, strictly inside a
  heading line (a child's title, or between a setext title and its underline — the
  insertion used to split the heading in two), inside a character, or between the CR
  and the LF of one line ending. **A library caller that passed such a title or offset
  now gets an error instead of a damaged document.** Every offset that was legal and
  did not cut a heading still works, including the one that appends after the last
  subsection. The parameter `offset_in_body` is renamed `offset`: it counts from the
  start of the body but may reach into the subsections, and the documentation of
  `InvalidSplitOffset` now says exactly what it refuses. The application is not
  affected: its dialogs and offsets already stayed clear of all of these.
- **omriss no longer keeps the processor busy while idle, and the Document Map is
  fast on large files** (RFC-086). omriss 0.17.0 and earlier re-drew the
  Document Map continuously, even when you were not touching anything: a little
  with a small file, and a whole processor core with a large one (an 8,000-item
  JSON file used 96 % of a core while idle). Every click in the map waited behind
  the drawing in progress, so on that file a click took about a second. Laptop
  users will have noticed the battery. Idle use is now near zero on every file,
  and the same click takes about 0.15 s. Two further causes are fixed with it:
  each row's entry was found by searching the whole tree from the top, and the
  map's tree was rebuilt on every focus change though only the selection had
  changed. What remains slow on very large files, the whole-document overview
  and the cost of a very long map, is planned work, not part of this fix.
- **Renaming a heading whose title spans several lines renames all of it**
  (RFC-070). A Markdown heading underlined with `===` or `---` can have a title
  over more than one line; omriss shows it as one title, but a rename replaced
  only the first line, so `para` / `second line` renamed to "New" read "New second
  line". Now every title line becomes the new title, and the underline, the body and
  the file's line endings are unchanged. Undo restores the original exactly.
- **A screen reader can tell the regions apart** (RFC-060). The toolbar was
  announced as "File", a menu that does not exist; it is now "Toolbar" /
  「ツールバー」. The footer had no name and is now "Status bar" /
  「ステータスバー」, and the main region is "Writing Area" /
  「ライティングエリア」 in every view — the welcome screen, the overview, plain
  file text and a file that cannot be shown — not only when a section is
  focused. English and Japanese. The window and the page now share one name —
  "Omriss", or "notes.md — Omriss" with a file open — where a screen reader on
  Linux used to announce the page as "Dioxus app", the name of the toolkit. On
  Linux, Orca still reads the section-actions button as a "combo box": that is
  WebKitGTK's doing (see Known Limitations).
- **Editing a section no longer rewrites line endings you did not touch, and Ctrl+S
  no longer moves the caret** (RFC-084). **If you edited a file with Windows (CRLF)
  line endings in omriss 0.17.0 or earlier, that file may now have mixed line
  endings:** typing in a section turned that whole section's lines into LF, and a
  line break omriss added at the end of the section was LF too. Your text is
  otherwise intact, and editors that show line endings will show the difference;
  omriss does not convert such files back, because it does not rewrite what you did
  not edit. From this version a CRLF file stays CRLF — the lines you leave alone,
  and every line break you type or omriss adds. The same fix covers a JSON
  container's raw-text editor and the plain file text. Separately, the line break
  that keeps the next heading on its own line is now added by one rule, in the
  file's own newline, and the caret stays where you left it instead of jumping to
  the line after it. **JSON text values:** in omriss 0.17.0 and earlier, editing a
  text value that contained a line break dropped the line break, and re-wrote every
  escape in it (`\u00e9` became `é`, `\/` became `/`) — your data was otherwise
  intact. A text value is now edited in a box that shows its line breaks, and only
  the characters you change are rewritten. Files whose lines end in a bare CR
  (classic Mac OS) now keep that ending for everything omriss writes into them.
  **Renaming a section in a CRLF file** used to turn that heading's line ending into
  LF (the same mixed-endings result as above); it no longer does, and joining a
  heading in a bare-CR file, which was refused, now works.
- **Opening a JSON file from the overview no longer changes it** (RFC-085).
  **In omriss 0.17.0 and earlier, if you opened a JSON file, clicked the
  "Document" card in the overview, and then went anywhere else (a Document Map row,
  Save), a JSON file that ends with a newline gained one more newline at the end.**
  A CRLF file gained a CRLF. A file with no final newline was not affected, nothing
  else in the file changed, and Undo took it back. The card set the editor's text
  from the wrong source, so omriss saw a change you had not made and committed it.
  The overview, Document Map, breadcrumb and search now open a node one way.
- **With a JSON file open, every pane now reads the JSON structure** (RFC-085).
  The overview, the section path above the editor, Esc and the up button, Search
  and the statistics had read a Markdown heading parse of the JSON text, which
  means nothing: the overview showed one "Document" card, the path was empty,
  Esc always went to the overview, every search result was labelled "Document"
  and opened the whole file, and the statistics said "0 sections". The overview
  now shows the members of the current level, each labelled with what it is
  (Text, Number, On/Off, or its item count); the path and Esc follow the
  structure; Search looks at the decoded text of each value, labels a result
  with its path and opens that value; and the statistics count values. The
  statistics message and the cards' counts are now translated into Japanese.
  Markdown behaves as before, except that the "Current Section" search scope
  now also covers the sections under the focused one.
- **A JSON file that cannot be read opens in plain file text, and the Document
  Map says why** (RFC-085). It used to open on an empty "Document" card while the
  Document Map told you to "Add headings with # to begin organizing" — advice for
  Markdown, and nothing said the file could not be read. Now the text is open (you
  can edit it with **Edit**, up to 1 MB), and the Document Map says: this file could not be
  read as JSON, you can view and edit its text in plain file text, and its
  structure is shown once it is valid JSON. Valid JSON with no members (`{}`, `[]`) says "This JSON
  has no keys or items to show." Every format now opens the same way — on its
  first top-level node, with the Document Map's highlighted row the node the
  Writing Area shows (a JSON file used to open with the first row highlighted
  and a different thing in the Writing Area). English and Japanese. Choosing
  **Back to editor** from such a file's plain file text no longer lands on an
  empty "Document" card: the editor area says the same sentence and has a button
  back to the text. A section with one subsection now says "1 subsection" (it said
  "1 subsections").
- **Search finds headings, and JSON keys** (RFC-077). Searching for a heading you
  can see in the Document Map used to say "No results": search covered only the text
  under a heading, which had been documented as a limitation since v0.3.0. It now
  finds the heading's title and opens that section, and a result says **Heading**
  (Markdown) or **Key** (JSON) so you can tell it from a text match. A section whose
  heading and text both match gives two results, the heading first; "Current Section"
  includes the focused section's own heading and those under it. A Markdown setext
  underline (`---`, `===`) is not heading text, and the "Item 3" labels omriss gives
  a JSON list's members are not in your file, so they are not searched. English and
  Japanese.
- **A file that cannot be opened, or saved, now says why in your language**
  (RFC-073). In Japanese, the open-failure dialog explained itself in English,
  and for a file you were not allowed to read it showed the operating system's own
  text (`Permission denied (os error 13)`) — on screen and to a screen reader.
  Each failure now has its own message, in English and Japanese, that says what
  happened and what to do: the file is not there (with its path), it is not UTF-8
  text (it used to say "UTF-8 Markdown", though JSON opens too), omriss may not read
  it, it is a folder, it could not be read, or omriss could not prepare it (which
  asks you to report it, and says nothing was changed). A save that fails says
  why too — no permission, a full disk, a read-only place, a folder that is gone —
  and that your writing is safe. The command-line message is translated, and so is
  the name of the file dialog's default filter ("All supported"). The dialog itself
  now reads as a message: its title says only "This file could not be opened.", the
  explanation and what to do are normal body text rather than a small monospace
  box, and its button says "Close" (it said "Cancel"). A system language
  given as `ja.UTF-8`, with no region, is now recognised as Japanese.
- **A JSON list's members are labelled in your language** (RFC-073). The members of
  a JSON array were named "Item 1", "Item 2" in English whatever the language; in
  Japanese they now read 項目 1, 項目 2 — in the Document Map, the overview's cards,
  the path above the editor, the editor's heading and a search result's path. For
  library users: **the title `omriss-core` gives a list member is now its number
  alone** (`"3"`, not `"Item 3"`); core is catalog-free and no longer writes the
  word, and the application adds it. The words are still not searchable, and a key
  you named "Item 3" is shown as you wrote it.
- **The section path reads from the left, on one line** (RFC-013). It was spread
  across the full width in equal gaps, and one long heading pushed it onto two or
  three lines. The path now starts at the left with the *up* button at the right
  edge; when it does not fit, the current section's title is cut first (its full
  title is the heading just below), then the ancestors, each with an ellipsis and its
  full title on hover; the root crumb is never cut. The "…" for a collapsed path is translated for screen
  readers (English and Japanese).
- **Tab no longer reaches controls hidden under the search panel or the settings
  popover** (RFC-059 §12.3a, found on Windows). Both are drawn over the window, so
  Tab used to walk out of them into the toolbar and Document Map underneath; they
  now keep Tab and Shift+Tab inside until closed with Esc, which returns focus to
  where they were opened. The settings popover is no longer announced as a menu: it
  holds a language choice, not menu items.
- **The welcome screen fills the window.** Its block was content-sized, so the
  status bar sat directly under it with empty space below; the status bar is now at
  the bottom and the welcome block is centred in the free space, as its styling
  intended.
- **Text on coloured buttons is readable in both themes** (RFC-030's contrast
  target, WCAG AA 4.5:1). The welcome screen's *Open…* button — dark text on the
  light theme's blue — measured 3.71:1, and the *Delete* button's white on the dark
  theme's red 2.52:1: the text colour was written as a literal while the
  background changes with the theme. Text on an accent or danger background now has
  its own per-theme token. The light theme's muted text (4.09:1 on panels) and
  accent text (4.27:1) are darkened to pass, and an unused skip-link style is
  removed. A test now checks every text-on-background pair in both themes, and
  refuses a literal text colour.
- **Focus no longer disappears** (RFC-059 §6.2a, RFC-060 F-4). When a dialog,
  Quick Actions, the search panel or the preview closes, or a view change removes
  the element that had focus, the WebView used to leave focus on the page
  background — no control focused, screen readers told nothing, and the next
  keyboard shortcut ignored. Focus now returns to where the overlay was opened
  from (a row menu's dialogs return to that row's *Section actions* button), or
  failing that to the view's main surface, or to the window itself. The same rule
  covers start-up: the first shortcut after launch works without a click.
- Plain file text in its read-only view can now take focus, so the keyboard can
  scroll it, and is announced as "Plain file text, read-only" (English and
  Japanese).
- **Ctrl+F puts the cursor in the search field** (RFC-059 §6.2b). The field's
  `autofocus` was never honoured by the WebView, so the panel opened with focus
  left where it was.
- **Shift+Tab no longer leaves Quick Actions** (RFC-059 §6.2, `RFC048-QA-019`):
  Tab and Shift+Tab cycle inside it at both ends. Dialogs, menus and the
  preview take their initial focus from the same single script, which replaces
  the scattered ones and the two invisible focus-boundary elements Quick
  Actions used (their English text was readable by a screen reader).
- Unsaved changes can no longer be hidden by a hash collision: omriss now keeps
  the saved text and compares it exactly, instead of comparing a length and a
  digest (RFC-069 §2.3). Undoing back to the saved text still reads as clean.
- Every place that commits a pending section edit before navigating — the
  breadcrumb, child-section links, Preview, the search panel and leaving the
  text area — now goes through one path (RFC-069 §2.4), so none of them skips
  the format check or leaves a stale draft behind. Internally, the Document
  Map asks for its add, rename and delete dialogs with a typed request rather
  than a status-line string (§2.5). No other visible change.
- After Ctrl+S (or any other action that commits a pending section edit)
  the unsaved-edit marker could stay lit although nothing was pending, and a
  later navigation pushed no undo record (RFC-069 §2.1).

## [0.17.0] - 2026-11-03

### Added

- **RFC-054 JSON editing — JSON is now Supported.** Select a text, number,
  or on/off value in the Document Map and edit it in place, validated as
  you type; select an object or array and edit its raw text via "Show this
  part as text" (the replacement must stay valid JSON and keep the same
  shape — an object can't become an array). Save writes the edited file;
  Undo restores it byte-exactly. Every edit changes only the bytes you
  touched — indentation, key order, and line endings elsewhere are
  untouched. `null` values, and adding/deleting/renaming/reordering
  keys or items, remain out of scope for this version. See
  `docs/src/file-formats.md` for the full picture of what "Supported"
  covers.
- **RFC-063 command-line file argument** — `omriss notes.md` opens that file
  at startup, through the same load path the Recent Files list already uses.
  `.md` and `.json` both work. A missing, unreadable, or directory path lands
  on the Welcome screen with a plain message rather than preventing launch;
  extra arguments are ignored (the first wins); an argument starting with
  `-` (e.g. `omriss --help`) is rejected with a plain message rather than
  parsed as an option — omriss takes a file path and nothing else. No
  argument behaves exactly as before.

### Changed

- **RFC-054 J7a app wiring — read half.** Clicking a JSON row in the Document
  Map now actually focuses it: the right panel shows the value's kind (Text,
  Number, On/Off, Empty) and its current content, or a group/list's item
  count and a raw-source preview. Nothing is editable yet — this half only
  wires up reading what J2/J5/J6 already compute; committing an edit, save,
  and undo integration is J7b. `.md` files are unaffected: the Markdown
  focus/edit path is untouched code, and RFC-063's own command-line
  screenshot check re-confirmed opening, navigating, and rendering a `.md`
  file live.
- **RFC-054 J6 container raw focused editing** — `JsonAdapter::validate_focused_edit`
  now accepts a raw-text replacement for a `Group`/`List` node (a JSON
  object or array), not just scalar values: the replacement must parse as
  valid JSON and keep the container's own kind (an object stays an
  object, an array stays an array — RFC-054 §8.5's conservative rule, no
  type-changing), and applies through the same `Document::replace_range`
  (J1) path scalar edits use, so only the edited container's own bytes
  change. `can_edit_content`/`can_show_plain_text` are now `Allowed` for
  `Group`/`List` nodes (previously `Disabled`, since J5 had nothing behind
  the affordance yet). Core-only, per
  `.git-exclude/reviewed/008-rfc-054-j5-scope-question.md` (governs J6
  too): no session, right-panel, or save/undo wiring, so none of this is
  reachable from the running app. JSON stays "Planned" in
  `docs/src/file-formats.md`; app wiring is J7.
- **RFC-054 J5 scalar value editing** — `JsonAdapter::focused_content`,
  `validate_focused_edit`, and `apply_validated_edit` are now real: a JSON
  scalar (string/number/boolean/null) can be validated and rewritten
  in-place through `Document::replace_range` (J1), preserving every byte
  outside the edited value's own range — indentation, key order, and line
  endings untouched, evidenced by byte-level before/after tests. Text
  values encode/decode through RFC 8259 string escaping; numbers reject a
  leading `+`, `NaN`, and `Infinity` (RFC-054 §8.2); booleans must write
  exactly `true` or `false`; `null` stays read-only in this slice (RFC-054
  §15 Q3: an edit may change a value, never its kind). Also closes
  RFC-054 J3F-IMPL-002: the Document Map row icon is no longer a
  hardcoded Markdown `#` — it now reflects each row's actual
  `StructureNodeKind` (`{}`/`[]` for JSON objects/arrays, unchanged `#`
  for Markdown sections). Core-only, per
  `.git-exclude/reviewed/008-rfc-054-j5-scope-question.md`: no session,
  right-panel, or save/undo wiring yet, so none of this is reachable from
  the running app. JSON stays "Planned" in `docs/src/file-formats.md`;
  app wiring is J7.
- **RFC-054 J4 friendly-message table** — adds
  `omriss_ui::StructureErrorKindCatalogKey`, mapping every
  `omriss_core::StructureErrorKind` to a localized message (RFC-053 §11)
  in both `en` and `ja`. Exhaustive: a future error kind without a
  message fails the build rather than falling back silently. Closes
  RFC-053 acceptance criterion 10, the last of its originally-open
  criteria. Internal only: nothing calls the mapping yet — no
  `StructureErrorKind` is shown to a user until scalar/container editing
  (J5/J6) can produce one through the running app.
- **RFC-054 J3 follow-up: structural creation controls now appear only
  for Markdown.** The Document Map's "+ Top" button was previously
  rendered for every open document regardless of format; on a `.json`
  file it could splice a Markdown heading into the JSON source,
  corrupting it (and writing the corruption to disk on Save). Not
  reachable in any released build.
- **RFC-054 J3 follow-up: a JSON file's Document Map now actually renders
  its contents.** The Document Map's tree widget starts every node
  collapsed, including the root; previously, nothing ever expanded the
  root for a freshly opened JSON file (Markdown relied on an auto-focus
  side effect that JSON correctly does not get), so a valid `.json` file
  opened to an empty-looking Document Map despite its structure being
  computed correctly. Root now expands unconditionally on open, for every
  format.
- **RFC-054 J3: `.json` files can now be opened.** The Open dialog offers a
  "JSON" filter alongside "Markdown". Opening a valid `.json` file shows its
  keys, nested objects/arrays, and scalar values as rows in the Document
  Map, the same left-panel tree Markdown headings already populate.
  Selecting a JSON row does not yet update the right panel — that lands
  with scalar editing (J5). Opening a `.json` file that is not strict JSON
  (RFC 8259) still opens successfully, with the source preserved exactly;
  the Document Map shows nothing for it rather than guessing at a
  structure, and the existing "Show plain text" button remains available
  to view the raw content. `.md` files are completely unaffected — every
  existing open/edit/organize/save/undo path is unchanged code.
- **RFC-054 J2 `JsonAdapter::build_structure`** — replaces the stub with a
  hand-written strict RFC 8259 parser and RFC-054 §5/§6 structure
  projection: objects, arrays, and every scalar type build a real
  `DocumentStructure`, with duplicate object keys preserved separately
  (never merged) and byte ranges retained for every value. No JSONC
  tolerance of any kind. Internal only: nothing under `crates/ui`/`crates/app`
  calls `JsonAdapter` yet — that begins with J3.
- **RFC-054 J1 `Document::replace_range`** — adds a format-neutral byte-range
  replacement primitive, routed through the same transactional path
  (`apply_replacement`) every other mutation uses, so undo history and
  revision update as one unit. Prerequisite for JSON (and any future
  non-Markdown format) editing: unlike `replace_section_body`, it is not
  scoped to a section body. Internal only: nothing calls it yet; no
  `omriss-ui`/`omriss-app` diff, no shipped Markdown behavior changed.
- **RFC-053 S6 `build_structure` takes the revision explicitly** — fixes
  `DocumentStructure.revision` always reporting `DocumentRevision::INITIAL`
  (S5-IMPL-001), which made `structure_command` fail against any document
  edited even once. `DocumentFormatAdapter::build_structure` now takes an
  explicit `revision: DocumentRevision` parameter; the caller (the session,
  from RFC-054+) supplies `document.revision()` alongside
  `document.source()`. Internal only: closes RFC-053's last open defect;
  no `omriss-ui`/`omriss-app` diff.
- **RFC-053 S5 `PlainTextAdapter`** — adds `omriss_core::PlainTextAdapter`,
  the RFC-052 §5.2 fallback format: exactly one node, no synthetic
  structure, every editing capability hidden except viewing.
  `ActiveAdapter` gains its `PlainText` variant. Internal only: this slice
  proves the parse-failure-recovery mechanism at the adapter boundary in
  `omriss-core`; `omriss-ui` and `omriss-app` are untouched, and nothing
  routes through it yet — that begins with RFC-054.
- **RFC-053 S4b `MarkdownAdapter` structure commands** — completes
  `omriss_core::MarkdownAdapter`'s `DocumentFormatAdapter` implementation:
  every structural command (move, promote/demote, rename, add, delete,
  join) now wraps the shipped RFC-023/024/025 operations, and focused-edit
  validation/apply wraps `replace_section_body`. Adds `ActiveAdapter` and
  stub `JsonAdapter`/`TomlAdapter`/`YamlExperimentalAdapter` (no parsing
  logic). Internal only: `omriss-ui` and `omriss-app` are untouched and
  nothing calls the adapter outside its own tests yet; all 239 baseline
  tests pass unmodified.
- **RFC-053 S4a `MarkdownAdapter` structure projection** — adds
  `omriss_core::MarkdownAdapter::build_structure`, projecting the shipped
  outline into the RFC-053 structure model while reusing every existing
  node id unchanged. Internal only: no adapter mutation exists yet, and
  nothing calls this method outside its own tests.
- **RFC-053 S3 `omriss-ui` reconciliation** — `omriss-ui` now consumes the
  `omriss_core` capability vocabulary (`Capability`, `NodeCapabilities`,
  `CapabilityReason`, `DraftState`) instead of defining its own
  `MapCapability`/`MapNodeCapabilities` copies, and the Document Map row
  menu's capability computation now calls into `omriss-core` instead of a
  duplicate `omriss-ui` implementation. No user-facing behavior changed:
  all eight capability catalog keys are unchanged, and every existing
  Document Map test passes with unchanged meaning.
- **RFC-053 S2 structure vocabulary** — adds `omriss_core::{DocumentStructure,
  StructureNode, StructureNodeKind, NodeCapabilities, Capability,
  CapabilityReason}` and a Markdown capability-computation function, ported
  from (not replacing) the shipped `omriss-ui` implementation. Internal
  only: `omriss-ui` and `omriss-app` are untouched, and no user-facing or
  API behavior changes.
- **RFC-053 S1 document format detection** — adds `omriss_core::DocumentFormat`
  and `omriss_core::formats::detection` (extension-based classification per
  RFC-052 §5.1). Internal only: nothing calls it yet, and no user-facing or
  API behavior changes.
- **RFC-052 product-scope documentation** — README and the mdBook
  introduction now describe omriss as a structured plain-text editor that
  starts with Markdown and is growing to support other plain-text formats,
  alongside a new `docs/src/file-formats.md` page recording the current,
  honest per-format status (Markdown fully supported; JSON and TOML planned;
  YAML under investigation) and the existing `.md`/`.markdown`/`.mdown`/`.txt`
  file-opening behavior. This is a documentation and policy change only: no
  format support is added, no file-dialog filter changed, and no code under
  `crates/` was touched.
- **Internal module split and clippy gate** — `crates/core/src/doc/structural.rs`
  and `crates/app/src/components/document_map_pane.rs` were split into smaller
  submodules to satisfy the project's file-size rule, and `index/index.rs` was
  renamed to `index/builder.rs` to fix a `clippy::module_inception` warning.
  Three `collapsible_if` warnings were also fixed using let-chains. The
  workspace now passes `cargo clippy --workspace --all-targets -- -D warnings`
  cleanly. This is a pure code-motion and lint-fix refactor with no
  user-facing change: all public APIs, `rsx!` markup, and behavior are
  unchanged, and the full test suite (239 tests) passes unmodified.
- **RFC-062 crate package name exchange** — the reusable document engine package
  is now `omriss-core`, while the desktop app package is now `omriss`. This
  makes `cargo run -p omriss` run the app. Library users should migrate Rust
  imports from `omriss::...` to `omriss_core::...`. The app package is marked
  `publish = false`; `omriss-core` is the publishable library package.
- **Breaking (library consumers): `MoveTarget::AsFirstChildOf` and
  `MoveTarget::AsLastChildOf` removed (RFC-065 §4/B7).** Neither ever
  adjusted heading levels, so neither ever actually created a child —
  `AsLastChildOf` duplicated `After`, and `AsFirstChildOf` split the
  target's own body instead of nesting under it. `MoveTarget` now has
  only `Before`/`After`. The desktop app never used either variant.
  Real child-placement semantics are re-proposed by RFC-058.
- **RFC-066 property-based tests.** Three properties now run over a generator
  biased toward the shapes that break things — replace-then-undo is byte-exact;
  a structural operation preserves the node count and the title multiset; and a
  body written into a section reads back exactly. They found four defects in
  their first outing that nobody had found by reading the code, and three more
  since, including every case in the `#word` family above.
- **RFC-067 §3.1 revision-keyed structure cache.** A JSON document's
  structure used to be rebuilt from source on every read — four to five
  full re-parses per keystroke while typing in the focused-content editor,
  plus another per Document Map render. `EditorSession` now caches one
  `DocumentStructure`, keyed on `DocumentRevision`: a cache hit is sound
  proof the source hasn't changed since it was built (revisions are
  monotonic), and a draft edit never bumps the revision, so per-keystroke
  reads share a single build instead of rebuilding from scratch each time.
  Measured on a 374 KB / 8000-item fixture: per-keystroke structure reads
  dropped from ~21 ms to ~4.7 ms, `focus()` from ~10.4 ms to ~2.6 ms, and
  the Document Map's own rebuild from ~18 ms to ~9 ms. Committing an edit
  and undo/redo still cost a real re-parse, correctly — the cache is
  invalidated on both. §3.2 (skip building the unused Markdown outline for
  non-Markdown documents) turned out not to be safe as specified: the
  outline is genuinely read for a JSON session today (the Overview Pane,
  JSON's default view on open, and the search-navigate path), so it is not
  in this release — see RFC-067's Status.

### Security

- **RFC-064 preview HTML sanitization.** The Markdown preview renders
  directly into the app's own WebView, not a sandboxed browser tab, so raw
  HTML in a document — `<img src=x onerror="...">`, a `javascript:` link,
  a `<script>` tag — could previously execute with the app's own
  privileges the moment its preview was viewed. Raw HTML is now always
  escaped to visible text rather than rendered; link and image
  destinations are checked against an allow-list (`http`, `https`,
  `mailto`, relative paths) and any other scheme, `data:` included, has
  its destination dropped while the link text or alt text is kept. This is
  a user-visible behavior change: HTML that used to render (`<table>`,
  `<details>`) now shows as text — see `docs/src/known-limitations.md`.
  The WebView's Content-Security-Policy hardening from RFC-064 §4.3 is
  **not yet shipped**: as specified it conflicts with dioxus-desktop
  0.7's own edit-streaming WebSocket and inline interop script, leaving
  the window blank — tracked separately pending a compatible policy.

### Fixed

- **Structural edits no longer damage neighbouring headings (RFC-065).** Seven
  defects in how a section edit joins the text around it, two of them
  release-blocking by `RELEASE_CHECKLIST.md`'s own list: typing into a document
  that ended in a bare heading destroyed that heading; moving a section in a
  file with no trailing newline welded it to its neighbour; promoting a
  top-level section teleported it to the end of the file; joining a section
  rewrote its heading as flattened plain text; a heading inserted into a CRLF
  document hardcoded LF; and deleting a section welded the sections on either
  side of it together. Every byte outside the section you edit is preserved.
- **An editor no longer mistakes `#word` for a heading marker (RFC-065
  §2.7–§2.9).** CommonMark requires an ATX heading's `#` run to be followed by
  a space, a tab, or the end of the line, so `#x`, `#1` and `#hashtag` are
  ordinary text. Three operations assumed otherwise when such text was the
  title line of a setext heading — one underlined with `===` or `---`:
  - typing into the section above it silently **renamed** it;
  - renaming it produced `#Foo` instead of `Foo`, and joining it **deleted the
    `#`** from your text;
  - promoting or demoting it **overwrote the title**, turning
    `#hashtag word` into `#ashtag word` — one character removed from the middle
    of a word, leaving a plausible-looking title you never typed.

  No bytes were lost in the first case and the file always remained valid, but
  a section you did not touch could change. All three are fixed, and the
  property suite now generates headings of this shape so they cannot return.
- **The Open dialog no longer hides JSON files.** The Markdown filter was
  registered first and so was the dialog's default, which meant pressing Ctrl+O
  to open a `.json` file showed a chooser in which that file did not appear.
  The default is now "All supported".
- **Delete Section and File Changed on Disk no longer open on their destructive
  button.** Both focused Delete and Overwrite respectively, so pressing Enter
  on arrival destroyed something — in the second case, changes another program
  had made to the file on disk, which omriss cannot undo. Both now open on
  Cancel, as the design always specified.
- **Windows now starts in the OS UI language.** `detect_locale()` only ever
  read `LC_ALL`/`LC_MESSAGES`/`LANG`, POSIX variables Windows does not set,
  so a Japanese Windows install silently started in English — RFC-043's
  "explicit setting, else OS locale, else English" startup order never
  reached its middle step on that platform. Windows now reads the user's
  preferred UI language directly from the OS; Linux and macOS are
  unaffected (still the same environment-variable lookup, unchanged). The
  Microsoft Store package now also declares Japanese support
  (`packaging/windows/AppxManifest.xml`), which would otherwise have
  advertised a language the app could never actually start in.

## [0.16.0] - 2026-07-15

### Changed

- **RFC-048 user-facing wording pass** — README, mdBook user pages, architecture
  notes, and GUI labels now consistently describe the left panel as the
  Document Map and the right panel as the Writing Area / Focused Content
  surface. Old "Command Palette" and raw-source labels were replaced with
  "Quick Actions" and "Plain File Text" wording in the English and Japanese
  catalogs.
- **RFC-048 re-review polish** — the RFC metadata now separates dependency
  and M10-bundle relationships, the wireframe uses the Markdown-facing
  `Writing Area` label, and the raw-source action consistently reads
  `Show plain file text`.
- **Header Search and Settings** — Search is now pointer-discoverable in the
  header, Settings contains the language selector, and the file path is shown
  in the footer only.

### Fixed

- **Focused drafts now apply before leaving the Writing Area** — toolbar and
  keyboard Back/Forward, search navigation, plain-file-text view, preview, and
  Open/New guards now account for local uncommitted text before changing view
  or document state.
- **Document Map action coverage** — row actions now include Add section after
  and Rename, backed by source-preserving section operations and undo history.

### Known Limitations

- **Quick Actions reverse Tab traversal deferred** — Quick Actions supports
  search, arrow-key command selection, Enter execution, and Escape/Ctrl+P
  dismissal, but Shift+Tab focus traversal inside the panel remains a known
  keyboard limitation tracked under RFC-059.

### Removed

- **Obsolete pre-RFC-048 app components** — removed the unexported legacy
  `FocusEditor` and `OutlinePane` source files so the tree no longer carries
  the old right-side structural-toolbar implementation.

## [0.15.6] - 2026-06-25

### Changed

- **"Show file text" moved from `⋯` row menu to the left panel footer** —
  replaces the "Up one level" button at the bottom of the Document Map. Always
  visible regardless of focus state. Styled as a dashed footer button.

- **"Up one level" moved to the breadcrumb right edge as an ↑ icon button** —
  removed from the Document Map panel; now lives in the breadcrumb bar of the
  right panel, flush right. Commits any pending draft before navigating up,
  then syncs the draft to the new focus.

- **Row click selects the section** — clicking anywhere on a `dx-swdir-row`
  now selects it and focuses the session, not just clicking the label span.
  The label has `pointer-events: none` so clicks pass through to the row div.
  The `+` and `⋯` buttons still stop propagation so they don't also trigger
  a row selection.

- **Action buttons always in a horizontal group** — `dx-swdir-row` is now
  explicitly `display: flex; align-items: center` so the caret, icon, label,
  and action buttons always sit in a single horizontal line. Removed the stray
  `background` declaration that was left from an earlier edit.

- **Auto-focus first section on file open** — after loading a file the first
  top-level section is immediately focused so the editor is ready without an
  extra click. On "New" (blank document) the outline panel is shown ready and
  the user clicks `+ Add section` to create the first H1; no dialog opens
  automatically.

- **Synthetic root row no longer rendered in the Document Map** — the document
  root (no title, no actions) was previously drawn as a blank first row, which
  shifted every real section row down one visual position. The `+`/`⋯` buttons
  then aligned to the wrong row, so clicking H1's `+` actually targeted H2 and
  added an H3. The root is now filtered out before rendering; H1 sections start
  at indent 0 and click targets line up with what the user sees.

### Fixed

- **H1 section showed no `⋯` menu** — the `⋯` button now correctly stops
  propagation so the `aside`'s `close_menu` handler does not fire in the same
  event bubble and instantly dismiss the menu that was just opened. Combined
  with row-level selection (the row is focused before `⋯` is clicked),
  `find_node` reliably finds the correct node to render `NodeRowMenu`.

- **"Add section" on an H1 added an H3 instead of an H2** — caused by the blank
  root row shifting click targets (see above). With the root row suppressed,
  the `+` button on an H1 row focuses the real H1, and the child level is
  computed as H2.

- **"New" no longer auto-opens the Add Section dialog** — a New document now
  shows the blank editor with the outline panel ready; the dialog opens only
  when the user explicitly clicks `+ Add section`.

## [0.15.5] - 2026-06-24

### Changed

- **MSRV raised to Rust 1.88** — the dependency tree requires it:
  `dioxus-swdir-tree-core 0.9.1` uses let-chains (stabilized in 1.88) and
  `rfd 0.17.2` (a transitive dependency of `dioxus-desktop 0.7.9`) only
  compiles on 1.88+. The previous `rust-version = "1.87"` could not build the
  app crate. Updated `Cargo.toml` and `README.md` accordingly.

- **Language switcher moved to status bar footer** — removed from the toolbar
  header; added to the right end of the `StatusBar` footer. Styled as
  `.statusbar-locale`: `background: transparent`, `color: var(--muted)`,
  `border: none`, `font-size: 11px`. Using CSS variables means it renders
  correctly on both light and dark OS themes without the contrast issues that
  appeared in the toolbar's OS-native `<select>`.

- **Outline item icon changed from `§` to `#`** — `#` is the Markdown heading
  marker, directly communicating "section" in this editor's context. Bold 11px,
  no font file required.

### Fixed

- **Outline tree item could not be collapsed** — the `use_effect` in
  `DocumentMapPane` re-expanded ancestors of the focused node on every session
  change, immediately undoing any manual collapse. Fixed by gating the expand
  pass on `item_tree.is_expanded(focused_sw).is_none()`: a `None` result means
  the node is new to the tree and needs its ancestors opened; an existing node
  is left alone so the user's expand/collapse state is respected.

## [0.15.4] - 2026-06-24

### Changed

- **Selected outline item is now visually prominent** — the widget's default
  selection highlight (`rgba(66,133,244,0.18)`) was too faint on the dark
  panel background. Overridden with `var(--accent-soft)` fill plus a solid
  `1px var(--accent)` inset outline, matching the app's existing focus-ring
  language.

- **Outline icons replaced** — `dioxus-swdir-tree` renders 📁/📂/📄 emoji by
  default (the `UnicodeTheme`), which carry file-system semantics inappropriate
  for a section outline. The emoji are suppressed via `font-size: 0` on
  `.dx-swdir-icon` and replaced with a neutral `§` glyph injected via CSS
  `::before`. The caret (`▸`/`▾`) already communicates branch vs leaf, so a
  single consistent icon is sufficient. No Rust changes required.

### Fixed

- **"Add section" dialog input not focused** — `autofocus: true` only fires on
  initial page load in a WebView; dynamically-mounted elements are ignored by
  the browser. Replaced with a `use_effect` call to `document::eval` that
  programmatically focuses the `.split-dialog-input` element after mount.

## [0.15.3] - 2026-06-24

### Fixed

- **"Add section" result not reflected immediately** — after confirming the
  split dialog, the Document Map and Focused Content pane showed no change
  until two or three more interactions forced a refresh. Root cause: the
  `handle_split_choice` action handler mutated the session but never called
  `sync_draft`, so the `draft` signal kept the pre-split body text and the
  right panel displayed stale content. The Document Map tree updated
  eventually only because unrelated session reads triggered its `use_effect`.
  Fixed by:
  1. Calling `sync_draft` after every successful split so the right panel
     immediately reflects the new section's body.
  2. Navigating focus to the newly created section after the split, so the
     user lands directly in the new section ready to write.
  3. Handling "Add section" from overview mode (no focused section) with a
     new `EditorSession::add_top_level_section` method that appends an H1
     at the document root, instead of failing silently with
     `CannotDeleteRoot`.

## [0.15.2] - 2026-06-24

### Changed

- **Domain-based source grouping across all three crates.** Each crate's
  `src/` directory is now organised by domain rather than left as a flat list
  of files.

  `omriss` (core):

  | Before | After |
  |--------|-------|
  | `src/document.rs`, `edit.rs`, `history.rs`, `revision.rs` | `src/doc/` |
  | `src/index.rs`, `outline.rs` | `src/index/` |
  | `src/preview.rs`, `structural.rs` | `src/doc/` (operate on `Document`) |
  | `src/error.rs`, `range.rs` | `src/` (cross-cutting primitives, kept at root) |

  `omriss-ui`:

  | Before | After |
  |--------|-------|
  | `src/navigation.rs`, `search.rs`, `view_state.rs`, `stats.rs` | `src/editor/` |
  | `src/file_profile.rs` | `src/file/` |
  | `src/commands.rs`, `document_map.rs` | `src/interface/` |
  | `src/i18n.rs` + `src/i18n/` | unchanged |
  | `src/session.rs` + `src/session/` | unchanged |

  `omriss-app`:

  | Before | After |
  |--------|-------|
  | `src/app.rs`, `app_ctx.rs`, `actions.rs`, `dispatch.rs` | `src/shell/` |
  | `src/file_dialog.rs` | `src/file/` |
  | `src/keyboard.rs` + `src/keyboard/` | `src/input/` |
  | `src/settings.rs` + `src/settings/` | `src/storage/` |
  | `src/components.rs` + `src/components/` | unchanged |

  Public API and all test counts are unchanged.

## [0.15.1] - 2026-06-24

### Changed

- **`dirs` dependency upgraded from `"5"` to `"6"`** — Dioxus already pulls
  `dirs v6` transitively; the workspace was pinning a duplicate `v5` copy.
  Upgrading to `"6"` removes the redundant compiled copy.

- **`Cargo.toml` internal dependency version references** changed from exact
  patch (`"0.15.0"`) to minor-only (`"0.15"`) so the workspace `version` field
  does not need to be updated in `[workspace.dependencies]` on every patch
  release.

- **Rust 2024 module style applied** — `mod.rs` files replaced by same-name
  sibling files where applicable:
  - `crates/app/src/components/mod.rs` → `crates/app/src/components.rs`
  - `crates/ui/src/i18n/mod.rs` → `crates/ui/src/i18n.rs`

- **Inline tests extracted to separate files** — `#[cfg(test)] mod tests { … }`
  blocks removed from source files; test code now lives in dedicated files:
  - `crates/app/src/keyboard.rs` → `crates/app/src/keyboard/tests.rs`
  - `crates/app/src/settings.rs` → `crates/app/src/settings/tests.rs`

- **`crates/core/tests/structural_ops.rs` split** — the 293-line monolithic
  integration test file is now a thin driver that delegates to four focused
  files in `tests/`:
  - `structural_ops_promote_demote.rs`
  - `structural_ops_delete_split_merge.rs`
  - `structural_ops_move_ops.rs`
  - `structural_ops_revision_guard.rs`

- **`crates/core/src/` logical grouping** introduced in preparation for
  structured-format adapters (RFC-052/053):
  - `src/doc/` — document model (`document`, `edit`, `history`, `revision`)
  - `src/index/` — heading tree (`index`, `outline`)
  - `error.rs`, `range.rs` remain at `src/` as cross-cutting primitives

- **CSS styles added** for `DocumentMapPane` and `FocusedContentPane` — the
  two components introduced in v0.15.0 shipped without matching stylesheet
  rules, leaving the left panel invisible. Styles for `.document-map-pane`,
  `.row-menu`, `.focused-content-pane`, and related classes are now present.

### Fixed

- **`components/mod.rs` doubled on build** — a previous `str_replace` appended
  a second copy of the original module block, producing 40 duplicate-definition
  errors when building `omriss-app`. The file is now a single clean block.

- **`FocusEditor` and `OutlinePane` unused-import warnings** — both superseded
  components were removed from the components module and from the `app.rs`
  import list. They are no longer compiled into the binary.

- **`DocumentMapNode` missing `PartialEq`** — the Dioxus `#[component]` macro
  requires all prop types to implement `PartialEq` for change detection.
  `PartialEq` is now derived on `DocumentMapNode`.

- **`focus_then` closure borrow error** — the closure in `NodeRowMenu` was
  declared immutably but captured signals requiring mutable access. Declared
  `mut`.

- **`DocumentMapPane` froze on "New"** — a Dioxus reactive loop: `session` was
  subscribed both inside `use_effect` and directly in the component render body
  (`let map_root = session.read()…`). A `session` change triggered the effect,
  which wrote a local signal, which triggered a re-render, which re-read
  `session`, which re-triggered the effect — infinite. Fixed by reading
  `session` only inside `use_effect` and storing the derived tree in a second
  local signal (`map_root_sig`) that the render body reads instead.

## [0.15.0] - 2026-06-24

### Added

- **Document Map panel** (`DocumentMapPane`) replaces the outline sidebar as
  the left-panel structure-organization surface (RFC-048, RFC-049). The panel
  owns all structural editing actions (move up/down, move inside/out, join with
  previous, delete, add section); they are no longer visible in the right
  content area. Per-node `⋯` row menus expose only the actions the active
  adapter permits, with plain-language disabled reasons from the i18n catalog.

- **Focused Content pane** (`FocusedContentPane`) replaces `FocusEditor` as
  the right panel (RFC-050). It contains only the body textarea, Preview
  toggle, save status, and read-only child navigation links. All structural
  controls have been removed from this area. Drafts apply on navigation, blur,
  save, and preview (apply-on-navigation; no primary "Done" action).

- **`omriss-ui::document_map` module** with `DocumentMapNode`,
  `MapNodeCapabilities`, `MapCapability`, `CapabilityReason`, and `DraftState`
  — the RFC-053 format-neutral types, Dioxus-free and fully unit-tested.

- **`EditorSession::document_map_nodes()`** builds a `DocumentMapNode` tree
  with per-node granular capability flags (`can_move_up`, `can_move_down`,
  `can_move_inside_previous`, `can_move_out_one_level`, `can_join_with_previous`,
  `can_add_inside`, `can_add_after`, `can_rename`, `can_delete`,
  `can_show_plain_text`) derived from sibling/parent state without exposing
  Markdown internals to the UI.

- **16 new i18n keys** (EN + JA) covering capability disabled reasons, Document
  Map action labels, and panel titles (`document_map.*`,
  `capability.disabled.*`, `focused_content.*`).

- **16 new unit tests** in `omriss-ui` for `DraftState`, `CapabilityReason`
  catalog keys, `DocumentMapNode` tree shape, and all capability edge cases.

### Changed

- `app.rs` now renders `DocumentMapPane` (left) + `FocusedContentPane` (right
  in focus mode) instead of `OutlinePane` + `FocusEditor`. Both old components
  remain compiled in for reference during the transition.

- RFC directory updated: RFC-048–056 imported to `rfcs/proposed/` in repo
  conventions (`NNN-slug.md`, `**Status.** Proposed` header). RFC-000 lifecycle
  checks pass. README index updated; next free RFC number: 057.

### RFC compliance

Implements RFC-048 (role split), RFC-049 (Document Map structural editing
surface), RFC-050 (Focused Content panel, no structure controls), RFC-051
(migration: old components kept, new components wired into layout). Lays
groundwork for RFC-052/053 (format adapter architecture). Does not touch
RFC-001 boundary: core has no Dioxus dependency; `dioxus-swdir-tree` remains
confined to `omriss-app`.

## [0.14.1] - 2026-06-23

### Changed

- GitHub badges.

## [0.14.0] - 2026-06-23

### Changed

- **App renamed to Omriss** (*omriss* = outlines in Norwegian).

- **Crate and directory restructure:**

  | Old | New |
  |-----|-----|
  | `crates/omriss-core/` · `omriss-core` | `crates/core/` · `omriss` |
  | `crates/omriss-ui/` · `omriss-ui` | `crates/ui/` · `omriss-ui` |
  | `crates/omriss-desktop/` · `omriss-desktop` | `crates/app/` · `omriss-app` |

  The `-desktop` suffix is dropped because there is no `-mobile` counterpart;
  `-app` is the neutral choice. Short directory names (`core/`, `ui/`, `app/`)
  are used inside `crates/`; the full crate names carry the `omriss` prefix.

- The produced binary is named **`omriss`** (via an explicit `[[bin]]` entry
  in `crates/app/Cargo.toml`), not `omriss-app`.

- All user-visible strings, config paths (`~/.config/omriss/`), Rust import
  paths (`use omriss::`, `use omriss_ui::`), and documentation updated.

- Upstream project edits applied: Cargo workspace reformatted with aligned
  keys and workspace-shorthand notation; `LICENSE` copyright filled in
  (`2026 nabbisen`); `.gitignore` expanded; `.vscode/` settings added;
  `crates/ui/src/session/mod.rs` renamed to `crates/ui/src/session.rs`
  (Rust 2024 module style).

## [0.13.3] - 2026-06-14

### Audit — five-dimension codebase review

**1 — RFC compliance:** All 47 done RFCs (000–046) verified against the
codebase. Every RFC has corresponding production code. No gaps found.

**2 — Dead code removed:**

- `AppSettings::clear_recent()` in `settings.rs` removed. It had no caller,
  no test, and no mention in any RFC or requirements document. The
  `#[allow(dead_code)]` suppression on `remove_recent()` is retained — that
  method is tested, has a clear future-UI use case, and shares the same
  pattern as `push_recent`.
- `AppSettings` fields `font_size` and `line_wrap` retained — they are
  explicitly planned in RFC-036 and requirements §9.8, and survive
  round-trips through the TOML settings file.

**3 — Tests extended to match requirements:**

The external design (§25) and app requirements (§17.1) mandate semantic
assertions for each fixture, not only byte-preservation. Nine fixtures had
only byte-preservation coverage in the source-preservation test suite.
Nine semantic tests were added to `fixture_catalog.rs`:

| Fixture | Assertion added |
|---------|----------------|
| `code_fences.md` | Heading-like text inside a fence is not indexed |
| `setext.md` | Setext headings are indexed as sections |
| `crlf.md` | CR+LF line endings survive parsing |
| `skipped_levels.md` | Skipped heading levels are handled without data loss |
| `no_headings.md` | A heading-free document has no child sections |
| `empty_bodies.md` | Sections with no body text still appear in the outline |
| `html_content.md` | An HTML comment containing `# Heading` is not indexed |
| `no_trailing_newline.md` | Source is byte-identical after parsing |
| `toml_front_matter.md` | TOML front matter is not treated as a heading |

**4 — Code–test alignment:** Structural ops and session tests were audited
against the production code. All assertions reflect actual behaviour. No
mismatches found.

**5 — Documentation corrected:**

- `README.md`: MSRV corrected from `1.85+` to `1.87+`.
- `docs/src/keyboard-reference.md`: "Edit" button → "Done"; "Add Child"
  → "Add section"; bare `⋯` toggle → "Arrange"; note that **Done** is
  only visible when the section has unsaved changes.
- `docs/src/structural-editing.md`: opening description updated to reflect
  the current layout (Arrange toggle for rearrangement ops; Add section
  always-visible in the child-sections area); "Add Child Section" heading
  renamed to "Add section".

### Changed

167 tests total (was 158).

## [0.13.2] - 2026-06-09

### Changed

Plain-language and clarity improvements adopted from an external UX review,
selected to fit layered's audience (Markdown-literate writers) rather than
the review's broader "non-technical user" framing. Wholesale changes that
conflicted with the product identity — hiding the word "Markdown", a
touch-first 16px/44px redesign, loading-spinner buttons for instant local
operations — were intentionally not adopted.

- **Button and control labels clarified:**
  - "Edit" (the body-commit button) → **"Done"**. The button committed the
    current draft; labelling it "Edit" while already editing was confusing.
  - "Add Child" → **"Add section"**. "Child" is tree-structure jargon.
  - The `⋯` structural toggle now shows a visible **"Arrange"** label
    beside the glyph instead of being icon-only, closing a discoverability
    gap.
  - Unsaved-changes dialog: "Discard" → **"Leave without saving"**.

- **Error messages rewritten to be calmer and recovery-oriented:**
  - Open failure now suggests trying another file.
  - Save failure now reassures that the writing is safe and points to
    Save As, rather than just stating the failure.
  - "Heading level limit reached" → "This section can't move any deeper."
  - "No adjacent sibling to merge with" → "There's no nearby section to
    merge into."

- **Accessibility:** the per-child `×` delete button gained an `aria-label`
  ("Delete section") so screen readers announce its purpose instead of just
  reading the glyph.

## [0.13.1] - 2026-06-09

### Changed

- **"Add section" button is now always visible.** Previously it was hidden
  inside the `⋯` structural toolbar, requiring two clicks before a child
  section could be created. It is now a persistent `+ Add section` button at
  the bottom of the child-sections area in focus mode — visible on every
  focused section, whether it already has children or not. The structural
  toolbar (`⋯`) retains the rearrangement and merge operations but no longer
  contains Add section.

- **Per-child delete button.** Each child section card now has a `×` button
  that navigates into the child and immediately opens the existing delete-
  confirmation dialog. This removes the two-step "zoom in, then open ⋯ and
  Delete" flow. Delete still requires confirmation; the `×` is styled as a
  subtle secondary action and uses the danger colour on hover.

- **Outline tree auto-expands on Add section.** After a child section is
  created, `OutlinePane` detects the node-count increase in `use_effect` and
  expands the parent node in the `ItemTreeView` if it was collapsed, making
  the new section immediately visible in the outline.

## [0.13.0] - 2026-06-09

Minor release consolidating the 0.12.1–0.12.7 patch series into a single
tagged version for downstream testing. The detailed entries for each patch
remain below. Highlights of the series:

- **Outline rendering** moved to `dioxus-swdir-tree` v0.9's `ItemTreeView`
  (0.12.5), retiring the hand-rolled list.
- **"Less is more" UX pass** (0.12.6): structural toolbar collapsed behind a
  toggle, status bar trimmed, welcome tutorial removed.
- **Architecture cleanup** (0.12.7): `app.rs` 573→199 ELOC and `session.rs`
  474→307 ELOC via focused module splits; dual selection models unified;
  document statistics wired into the command palette.
- **Correctness fixes**: i18n sort-order and missing-key bugs, a clippy
  lint, and several stale-documentation corrections.

### Added

- Pure-logic unit tests for the desktop shell: keyboard shortcut mapping
  (`interpret_code`) and recent-files management (`AppSettings`). 158 tests
  total. Documented in `TESTING.md` why the Dioxus component/hook/end-to-end
  testing styles are intentionally not used.

## [0.12.7] - 2026-06-09

### Changed

All three "findings to track" from the v0.12.6 audit report resolved.

**A — ELOC guideline: over-500 and over-300 files split**

- `app.rs` (573 → 199 ELOC) split into four files. `Signal<T>: Copy` lets
  every action handler take an `AppCtx` struct (one bundled argument) instead
  of eight separate signals:
  - `app_ctx.rs` — `AppCtx` bundle, `Modal` enum, `sync_draft`,
    `commit_pending`
  - `actions.rs` — all file/session action handlers (`handle_load`,
    `handle_save`, `handle_open_guarded`, `handle_new_guarded`,
    `handle_unsaved_choice`, `handle_ext_modified_choice`,
    `handle_confirm_delete`, `handle_split_choice`)
  - `dispatch.rs` — keyboard command dispatch (`dispatch_command`) and
    palette dispatch (`dispatch_palette`)
  - `app.rs` — signal declarations, `use_callback` wrappers (one line
    each), sentinel intercept, and the `rsx!` render tree

- `session.rs` (474 → 307 ELOC) split into a submodule:
  - `session/mod.rs` — struct, constructors, accessors, navigation, edit ops
  - `session/structural.rs` — structural editing façade (RFC-023..026):
    `can_promote` / `promote_focused` / `demote_focused` / `move_focused` /
    `merge_focused_up` / `split_focused` / `delete_focused` and the six
    `can_*` guards
  - `session/outline_bridge.rs` — `OutlineNode`, `outline_nodes()`,
    `build_outline_node`

**B — Dual selection models unified**

- `selected_card: Signal<usize>` removed from `OutlinePane` props and its
  sync code removed. `ItemTreeView` (dioxus-swdir-tree) manages its own
  selection and keyboard navigation internally; `selected_card` now lives
  only in `OverviewPane` where it drives the main-canvas card highlight.

**C — Stats module wired to UI**

- "Show Statistics" command (`view.stats`) added to the command palette.
  Selecting it writes word count and section count to the status bar as a
  one-time message, making `EditorSession::stats()` reachable from the UI.
  `view.stats` i18n key added to both `en` and `ja` catalogs in correct
  sorted position.

### Fixed

- `i18n/en.rs` and `i18n/ja.rs`: `struct.toolbar.toggle` was out of sort
  order (before `struct.delete` instead of after `struct.split`), breaking
  the binary-search catalog invariant. `welcome.tagline` was never inserted
  (multi-line match failed silently). Both corrected; 47 i18n tests pass.
- `preview.rs`: collapsed two identical link-rendering branches (clippy
  `clippy::if_same_then_else`).

## [0.12.6] - 2026-06-09

### Changed

Three UI simplifications applying the "less is more" design principle —
users start as immature; advanced features should be discoverable, not
front-and-centre.

- **Structural toolbar collapsed by default.** The seven structural-editing
  buttons (Promote, Demote, Move ↑, Move ↓, Merge ↑, Split, Delete) are now
  hidden behind a single `⋯` toggle button in the focus editor. One click
  reveals the toolbar; another hides it. The toolbar state is local to the
  current focus session (resets when zooming out). Expert users still have
  full access; new users are no longer confronted with seven unfamiliar
  buttons on first use.

- **Status bar trimmed.** Word count, section count, and the newline-style
  label (LF/CRLF) have been removed from the always-visible status bar.
  Remaining: live status/error messages, unsaved-changes indicator, file
  name. The RFC-046 statistics module is retained in `layered-ui` for future
  use (e.g. a command-palette "Show Statistics" action).

- **Welcome screen tutorial removed.** The five-step onboarding list was
  shown on every launch, becoming noise for returning users. Removed.
  The title, tagline, Open/New buttons, and recent-files list remain.

## [0.12.5] - 2026-06-09

### Changed

- **Outline pane now uses `dioxus-swdir-tree` v0.9's `ItemTreeView`.**
  `dioxus-swdir-tree` v0.9.0 shipped RFC-012 (generic item tree) and
  RFC-013 (item tree drag-and-drop), which implement exactly what the
  feature request described. The hand-rolled `OutlinePane` for loop is
  replaced by `ItemTreeView<String>`:
  - Expand/collapse, keyboard navigation (Up/Down/Left/Right/Enter/Home/End),
    and incremental search are handled by the widget.
  - `ItemTree::set_tree` is called on every session change; key-based
    diffing preserves expansion state across pure body edits and resets it
    when the heading structure changes (expected behaviour).
  - Drag-and-drop is disabled (not enabled via `with_drag_and_drop`);
    structural editing remains through the existing toolbar buttons.
- `EditorSession::outline_nodes() -> OutlineNode` added to `layered-ui`:
  converts the full document `Outline` into a `OutlineNode` tree (plain
  `u64` keys + `String` titles) without exposing `layered-core` types to
  the desktop crate.
- `dioxus-swdir-tree = { version = "0.9", default-features = false }` added
  to `layered-desktop` dependencies (`default-style` disabled; the existing
  `assets/style.css` themes the outline pane instead).

## [0.12.4] - 2026-06-07

### Fixed

- **Outline pane showed nothing.** The `for` loop in `OutlinePane` used a
  `{ let …; rsx! { … } }` block as its body. In Dioxus 0.7 this pattern
  silently produces no output — the inner `rsx!` call inside a Rust block
  is not forwarded to the parent element. Fixed by removing the wrapper
  block and capturing per-iteration values directly in the event-handler
  closures (`let id = item.id; move |_| { … }`), which is the correct
  Dioxus 0.7 pattern.

## [0.12.3] - 2026-06-07

### Fixed

- **"New" button on the welcome screen did nothing.** `is_welcome` was
  computed as `source().is_empty() && !is_dirty()`, which remained true
  after "New" because a freshly created empty document satisfies both
  conditions. Fixed by adding a `document_open: bool` field to
  `EditorSession`:
  - `new_empty()` sets `document_open = false` — startup placeholder,
    keeps the welcome screen.
  - New method `new_document()` sets `document_open = true` — used by all
    three "New" code paths (direct click, save-then-new, discard-then-new),
    dismisses the welcome screen and shows the editor.
  - `is_welcome` is now simply `!session.document_open()`.

## [0.12.2] - 2026-06-07

### Fixed

- **Linux build failure**: added `libjavascriptcoregtk-4.1-dev` and
  `libssl-dev` to the required system package list in `PLATFORMS.md`,
  `getting-started.md`, and the `Cargo.toml` comment. Both packages are
  required by Dioxus 0.7's desktop renderer on Linux but were missing from
  the documentation.

### Changed

- **MSRV restored and corrected to 1.87**: `rust-version = "1.87"` is now
  set in the workspace `Cargo.toml`. The previous value of 1.85 was removed
  in v0.12.1 because it could not be verified; a full scan of the 631-package
  dependency tree (`cargo metadata`) found that `wit-bindgen 0.51` (a
  transitive dep of Dioxus 0.7) requires Rust 1.87. All other transitive
  dependencies state 1.85 or lower.

## [0.12.1] - 2026-06-07

### Changed

- **Renamed: `layerd` → `layered` throughout the entire codebase.** The
  previous name was a typo/abbreviation that caused confusion. All crate
  names (`layered-core`, `layered-ui`, `layered-desktop`), Rust module
  paths, the app title in both i18n catalogs, the OS config directory
  (`~/.config/layered/`), and all documentation files have been updated.
  110 files changed; no functional behaviour modified.

## [0.12.0] - 2026-06-07

Post-MVP expansion — two Future RFC items promoted to implemented:

### Added

**RFC-045: Markdown Preview Pane**

- A **Preview** button appears in the editor-actions bar when a section is
  focused. Clicking it (or pressing **Ctrl+Shift+P**) commits the pending
  draft and switches to a rendered HTML view of the section body.
- The rendered preview uses a manual pulldown-cmark event walker — no
  additional C build-script features required. Supported: headings H1–H6,
  paragraphs, bold, italic, strikethrough, inline code, fenced code blocks,
  unordered and ordered lists, block quotes, links, images, tables,
  task-list checkboxes, horizontal rules, hard/soft breaks, raw HTML pass-through.
- Preview is read-only. The source-preservation invariant is unaffected:
  `section_html` and `document_html` are pure functions over the outline.
- `PreviewPane` component with `role="region"` and accessible back-to-edit
  button. Scoped `.preview-body` CSS styles the rendered Markdown.
- 7 new tests in `crates/layered-core/src/preview.rs` covering bold, headings,
  empty body, unknown node, Japanese text, code fences, and HTML escaping.

**RFC-046: Document Statistics**

- The status bar now shows word count and section count for the open document.
  When a section is focused, the focused-section word count is shown first:
  `42 words / 1 234 words · 17 sections`.
- `layered_ui::stats` module with `DocumentStats`, `word_count`, and
  `compute_stats`. Statistics recompute only on committed edits (not per
  keystroke), following the render-boundary policy from RFC-033.
- 6 new tests covering zero, normal, leading/trailing whitespace, focused
  scope, section count, and post-edit update.

### Changed

- `AppSettings::remove_recent` and `clear_recent` marked `#[allow(dead_code)]`
  (reserved for future clear-recents UI).
- Workspace version bumped to 0.12.0.



## [0.11.0] - 2026-06-07

Phase G release (M8 — Cross-Platform Delivery, RFC-035..038; M9 — Production
Readiness, RFC-039..042). All 45 design RFCs are now implemented.

### Added

**Cross-platform delivery (M8):**

- **App settings with persistent recent files** (RFC-036): `AppSettings`
  stored as TOML in the OS config directory. Recent files (up to 10) are
  loaded on startup and shown on the welcome screen. Opening a file adds it
  to the list automatically; stale paths are filtered on load. Backed by
  `dirs`, `serde`, and `toml` workspace dependencies.
- **Recent files welcome screen** (RFC-036 / RFC-041): The welcome screen now
  shows a five-step onboarding guide and the recent-files list with file name
  and directory. Clicking an item opens the file immediately.
- **Platform documentation** (RFC-035): `PLATFORMS.md` documents the support
  matrix, required Linux system packages, keyboard modifier policy, file dialog
  backend, config directory paths, and known constraints per platform.
- **Packaging and release checklist** (RFC-037 / RFC-038 / RFC-042):
  `RELEASE_CHECKLIST.md` covers pre-release gates, data-integrity tests,
  per-platform smoke test workflow, artifact matrix with checksum instructions,
  unsigned build policy, and the required sign-off form.

**Production readiness (M9):**

- **Structured open-error dialog** (RFC-039): `OpenOutcome::Failed` now carries
  a plain-language `cause` string. File-open failures show an `ErrorDialog`
  modal with the specific reason (permission denied, not valid UTF-8, file not
  found) instead of a bare status-bar message. `ErrorDialog` is a reusable
  component for future error surfaces.
- **`open_markdown_path`** (RFC-039): opens a file at a known path without
  displaying a dialog, used by the recent-files list and testable in isolation.
- **Test strategy documentation** (RFC-040): `TESTING.md` formalises the test
  pyramid, fixture catalog, regression policy (reproduce → classify →
  fix → keep test), and CI requirements.
- **4 new regression tests** (RFC-040): empty document, whitespace-only
  document, edit-last-preserves-first, and UTF-8 multibyte body edit are now
  in `tests/source_preservation.rs`.
- **Known limitations page** (RFC-041): `docs/src/known-limitations.md`
  documents read-only raw source, setext promote/demote constraint, focus-return
  WebView limitation, deferred features, and what is explicitly not limited.
- **Release policy in README** (RFC-042): public releases require explicit
  product-owner sign-off; unsigned build verification instructions added.

### Changed

- `WelcomeScreen` gains `recent_files: Signal<Vec<String>>` and
  `on_open_recent: EventHandler<String>` props; all callers updated.
- Workspace version bumped to 0.11.0.
- `SUMMARY.md` updated with Known Limitations and Architecture pages.



## [0.10.0] - 2026-06-07

Sixth + seventh milestone release (M6 — Accessibility Hardening, RFC-027..030;
M7 — Performance and Large Document Readiness, RFC-031..034).

### Added

**Accessibility (M6):**

- **Semantic landmark regions** (RFC-027): toolbar rendered as `<header
  role="toolbar">`, the outline side-panel as `<aside>`, keeping `<main>` for
  the focus editor and `<footer>` for the status bar. Interactive elements
  across every component carry explicit accessible names.
- **Keyboard focus after zoom** (RFC-028): the body editor textarea now
  receives `autofocus` when a section is entered, so keyboard-only users land
  directly in the editor without extra Tab presses.
- **Polite vs assertive live regions** (RFC-029): the status bar now uses
  `aria-live="assertive"` for error keys (anything starting with `error.`) so
  screen readers interrupt to announce failures, while save confirmations and
  status updates remain `polite`. Save-failure status now includes an inline
  **Save As** recovery affordance rendered as a button (RFC-029 error pattern).
- **Light theme via `prefers-color-scheme: light`** (RFC-030): CSS custom
  properties remap the full token set to a light palette automatically.
- **Reduced-motion support** (RFC-030): `@media (prefers-reduced-motion:
  reduce)` disables all transitions and animations site-wide.
- **Enhanced focus ring** (RFC-030): `:focus-visible` rule now applies `!important`
  to ensure visibility overrides component-level styles. Focus ring is visible
  in both light and dark themes at sufficient contrast.
- `dirty-indicator` in toolbar now carries `aria-label` for screen readers.

**Performance and large-document readiness (M7):**

- **Three new test fixtures** (RFC-034): `large-10k-words.md` (~15 000 words,
  deterministically generated), `academic-paper.md` (realistic academic
  structure with nested sections and references), `technical-rfc.md` (RFC-style
  document with code fences and tables in body ranges). All fixtures are
  version-controlled and covered by golden tests.
- **Fixture catalog** (RFC-034): 11 new tests in
  `crates/layered-core/tests/fixture_catalog.rs` verify outline shape, heading
  count, round-trip byte-preservation, and source integrity across every
  fixture.
- **Criterion benchmarks** (RFC-031): `crates/layered-core/benches/indexing.rs`
  measures parse+index, section body replacement, promote, move, and split on
  small, medium, and large fixtures. Run with `cargo bench -p layered-core`.
- **Architecture documentation** (RFC-033): `docs/src/architecture.md` records
  the render boundary contract, state ownership table, re-index lifecycle, and
  anti-patterns. Added to `SUMMARY.md` alongside a new structural-editing
  user guide page.

### Changed

- `StatusBar` gains an `on_save_as: EventHandler<()>` prop for the inline
  recovery affordance; all callers updated.
- Workspace version bumped to 1.0.0.



## [0.9.0] - 2026-06-07

Fifth milestone release (M5 — Structural Editing, per RFCs 023–026).

### Added

- **Promote / Demote heading** (RFC-023): raise or lower a section's ATX
  heading level by one step (`#`→`##` or vice-versa). Guards reject H1
  promote, H6 demote, and Setext headings (with a clear message directing
  the user to convert via raw view). Only the heading marker bytes change;
  all body text, child sections, siblings, and unrelated bytes are preserved
  exactly.
- **Move section up / down** (RFC-024): swap a section with its previous or
  next sibling. The full subtree (`full_range` — heading + body +
  descendants) is extracted and reinserted as a single source-text operation.
  Cyclic moves (into own descendants) and self-moves are rejected with typed
  errors before any mutation.
- **Delete section** (RFC-025): removes a section's `full_range`. A
  confirmation dialog (RFC-026 guard) displays the title and child count
  before the user can proceed. Fully undoable via Ctrl+Z.
- **Add child section (split)** (RFC-025): a dialog collects the new
  section title; the heading is inserted at the end of the focused body,
  splitting off a new child. Undo restores the original body.
- **Merge up** (RFC-025): removes a section's heading line, making its body
  a continuation of the previous sibling's body. Undo is byte-exact.
- **Structural edit validation framework** (RFC-026): `StructuralEditError`
  enum centralises preflight rejections: `RevisionMismatch`, `StaleNode`,
  `InvalidLevel`, `CannotMoveIntoDescendant`, `CannotDeleteRoot`,
  `NoAdjacentSibling`, `UnsupportedHeadingStyle`, `InvalidSplitOffset`.
  Every structural op rolls back automatically on re-index failure, preserving
  the pre-edit source.
- `layered_core::structural` module exposed as `pub`; `MoveTarget` and
  `StructuralEditError` re-exported from `layered_ui`.
- 23 new golden tests in `tests/structural_ops.rs` covering every operation,
  each error variant, undo round-trips, and byte-preservation invariants.
- 20 new i18n keys for structural ops, dialogs, and error messages (en + ja).



## [0.8.0] - 2026-06-07

Fourth milestone release (M4 — Navigation and Search, per RFCs 019–022).

### Added

- **Sibling and depth navigation** (RFC-020): Parent / First Child / Prev /
  Next buttons appear in the focus editor beneath the breadcrumb and title.
  Clicking any of them commits the pending draft first, then navigates.
  `EditorSession` exposes `navigate_parent`, `navigate_first_child`,
  `navigate_prev_sibling`, `navigate_next_sibling` and `sibling_info`.
- **Whole-document and section-scoped search** (RFC-021): `Ctrl+F` opens a
  slide-in search panel. Query is case-insensitive and UTF-8-safe; results are
  grouped by section path with a preview snippet. Selecting a result focuses
  the containing section and closes the panel. `layered_ui::search` module
  provides `search_document` / `search_section` as pure functions over
  `Document`.
- **Command palette** (RFC-022): `Ctrl+P` opens a filterable command list
  drawn from the static `layered_ui::commands::COMMANDS` registry. Each entry
  shows the command title and default shortcut. Selecting a command executes
  the corresponding app action. `filter_commands` is testable with a mock
  localizer.
- **Focus history with stale-node reporting** (RFC-019): `Alt+←` / `Alt+→`
  back/forward history was already implemented; this release adds non-blocking
  status feedback (`nav.stale_section`) when a history target no longer exists
  after a document edit. `EditorSession::prune_and_report` returns `true` when
  pruning occurred so the UI can surface the message.
- `Esc` now also dismisses the search panel and command palette before
  triggering zoom-out.
- `layered_ui::navigation` module with `SiblingInfo` and `sibling_info()`.
- `layered_ui::search` module with `SearchMatch`, `search_document`,
  `search_section` and 5 tests including a UTF-8 range-validity check.
- `layered_ui::commands` module with `CommandSpec`, `COMMANDS` and
  `filter_commands`; 3 unit tests.
- 15 new i18n keys in both English and Japanese catalogs (search, palette,
  navigation labels, stale-node message).

### Changed

- Workspace version bumped to 0.8.0.
- `app.rs` wired with search/palette overlay signals; all signal mutations
  continue to follow the `let mut sig = sig` shadowing pattern required by
  Dioxus 0.6 `Writable::set(&mut self)`.

## [0.2.0] - 2026-06-07

Second milestone release (M2 — Basic Desktop UX, per RFCs 010–014).

### Added

- **Desktop application shell** (RFC-010): welcome screen for new sessions,
  dirty indicator `●` in the toolbar, Save As button, document name display,
  and status bar covering ready/saved/unsaved/error states.
- **Outline and overview UI** (RFC-011): heading cards in the main canvas
  show level badges (H1…H6), child counts, and keyboard-selected highlight.
  Arrow-key navigation + Enter to zoom into any visible card; empty/headingless
  document state with hint text.
- **Focus editor** (RFC-012): breadcrumb header, section title with level
  label, textarea with `aria-label`, local-dirty indicator `●`, commit on
  blur and on the Edit button. Failed commits keep the draft text so the user
  can see and recover their unsaved work.
- **Breadcrumb navigation** (RFC-013): `<nav aria-label>` with `aria-current`
  on the current segment; long paths collapse to root › … › parent › current;
  clicking any ancestor navigates and commits pending draft.
- **Keyboard interaction** (RFC-014): Ctrl/Cmd+O/S/Shift+S, Ctrl/Cmd+Z/Y,
  Alt+←/→, Esc (commit + zoom out), Enter (zoom in from overview), ↑/↓
  (card selection) — all wired through a pure `interpret()` function and a
  global `onkeydown` handler on the app div.
- **Outline side panel** (RFC-011): left-panel `<nav role="listbox">` with
  roving tabindex; keyboard Enter/Space to zoom; Up one level button when
  focused; keyboard hint for sighted users.
- Keyboard shortcut reference page added to the mdBook user guide.

### Changed

- `app.rs` refactored to `use_callback` pattern (Dioxus 0.6 `Writable` trait
  uses `&mut self`; `let mut sig = sig` shadowing inside callbacks makes
  closures `Fn` and fully `Copy`-shareable).
- `file_dialog.rs` handles open/save I/O; `keyboard.rs` is pure and
  dependency-free from editor state.

## [0.7.0] - 2026-06-07

First milestone release (M0 "Core Document Engine" + M1 "Layered Editing MVP"
foundations, per the roadmap and RFCs 001–009, 043, 044).

### Added

- `layered-core`: canonical-text document model with derived outline index
  over `pulldown-cmark` (ATX + Setext headings, code fences and YAML/TOML
  front matter excluded), ordinal-path `NodeId`s stable across body edits,
  byte-exact section-body replacement with optimistic revision checking,
  and bounded byte-exact undo/redo.
- Golden integration suite: 13 fixture documents (Japanese text, CRLF,
  duplicate titles, skipped heading levels, HTML blocks, front matter,
  missing trailing newline, …) verified for source preservation and
  undo/redo round-trips on every section.
- `layered-ui`: `EditorSession` facade (content-based dirty tracking,
  focused-body commits, dead-focus pruning after structural edits),
  browser-style focus navigation history, and i18n catalogs (English,
  Japanese) with graceful fallback.
- `layered-desktop`: Dioxus desktop shell — outline pane, focus editor with
  breadcrumbs and subsection cards, undo/redo/back/forward toolbar, open/save
  dialogs, runtime language switching.
- Project documentation: README, mdBook user guide skeleton, 44 RFCs under
  the lifecycle policy.
## [0.3.0] - 2026-06-07

Third milestone release (M3 — File Lifecycle and Recovery, per RFCs 015–018).

### Added

- **Raw Markdown source view** (RFC-017): Ctrl+` toggles a read-only overlay
  displaying the exact canonical text with line count. Back to Structure returns
  to the previous outline or focus mode. Status bar shows a "Raw Markdown
  Source" badge when active.
- **Unsaved changes guard** (RFC-016): opening or creating a new document while
  the current document is dirty shows a three-button dialog (Save / Discard /
  Cancel). Save commits pending draft, saves to disk, then proceeds only on
  success.
- **External modification detection** (RFC-015): when saving, if the file on
  disk has a newer mtime than when it was last written by layered, a dialog
  offers Overwrite / Save As / Cancel before touching the disk.
- **Atomic save** (RFC-015, NFR-REL-003): saves write through a temp file
  then rename, so a crash mid-write cannot corrupt the original.
- **UTF-8 BOM preservation** (RFC-018): files with a UTF-8 BOM are opened with
  the BOM stripped internally; it is re-prepended on save.
- **Line ending detection** (RFC-018): `FileTextProfile` detects LF / CRLF /
  Mixed at open time; the status bar shows the policy label.
- **`EditorSession::open_with_profile`**: desktop crate passes pre-detected
  profile on open rather than re-running detection in the session.
- `layered_ui::file_profile` module exported as public API.
- Keyboard reference page updated with Ctrl+` shortcut.
