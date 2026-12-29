# Keyboard Reference

Omriss is fully usable with a keyboard. This page lists every shortcut.

*On macOS, **Cmd** is used where the table shows **Ctrl**.*

**Letters follow the key you read.** A shortcut with a letter is on the key that has that
letter *printed on it*, whatever the keyboard. On a German keyboard **Ctrl+Z** is the key
labelled Z (where a US keyboard has Y); on a French one it is the key labelled Z (where a US
keyboard has W). Where a layout has no Latin letters (Russian, Arabic, Greek), the letter is the
key that has it on a US keyboard. Esc, Enter, the arrows and the backquote are the same
physical keys on every layout. While an input method is composing (Japanese, for example), no
shortcut is taken: its Enter and Esc and Ctrl+Z are the input method's.

**Signs follow the key you read too.** **Ctrl++**, **Ctrl+=**, **Ctrl+-** and **Ctrl+,** are the keys that
show those signs on your keyboard, with or without Shift: the sign decides, not where the key is. A key whose
sign is not one of these (the **0** key on a French keyboard shows *à*, and on an Arabic one a digit of its
own) is the key in the place of the **0** on a US keyboard, and **Ctrl+0** is that key. **Ctrl+`** is the key
left of **1** on German, French and Japanese keyboards; the plain file text is also always in Quick Actions.

Every command in Quick Actions does what its name says; Quick Actions itself is not listed
there, and the key beside each command is the one that works.

## File Operations

| Keys | Action |
|------|--------|
| Ctrl+O | Open a Markdown file |
| Ctrl+S | Save (commits any pending body edit first) |
| Ctrl+Shift+S | Save As — prompts for a file path |

## Navigation

| Keys | Action |
|------|--------|
| **↑** / **↓** | Move selection in the Document Map or overview |
| **Enter** | Open the selected heading's section (when in overview) |
| **Esc** | Dismiss search/palette · go up one level (commits pending edit) |
| Alt+← | Back — return to the previous focus location (commits pending edit) |
| Alt+→ | Forward — re-enter the next focus location (commits pending edit) |

In the overview, **Enter**, **↑** and **↓** act when the keyboard is on a card or
on no control, and the keyboard goes with the highlight: after **↓** it is on the card that
is now selected. On a card, **Space** opens it, as Enter does. On a button, Enter presses that button
and does nothing else.

## Moving between the parts of the window

| Keys | Action |
|------|--------|
| F6 | Next area: the toolbar, the Document Map (when it is shown), the Writing Area, the preview (when it is open), and round to the toolbar |
| Shift+F6 | Previous area, the other way round |
| F9 | Show or hide the Document Map (hiding it while the keyboard is in it puts the keyboard in the Writing Area) |

"Go to the toolbar", "Go to the Document Map" and "Go to the Writing Area" are in Quick Actions, without keys of
their own. "Go to the Document Map" shows the map if it is hidden, and puts the keyboard on the current section.

## Writing Area: Sibling and Depth Navigation

The navigation bar beneath the section title offers four buttons:

| Button | Action |
|--------|--------|
| ← Previous | Prev sibling (same parent, one earlier in source) |
| ↑ Parent | Parent section (or overview if at top level) |
| ↓ First Child | First child section |
| Next → | Next sibling (same parent, one later in source) |

Disabled buttons are shown but not interactive; they indicate the edge of the structure.

## Writing Area: Preview

Below the section text editor, the footer contains:

| Control | Action |
|---------|--------|
| **Preview** button | Toggle rendered Markdown preview (same as Ctrl+Shift+P) |
| **Load remote images** button | In the preview, only when it holds an image from a web address: loads those images for this document, this session. Reachable with Tab |

Structure actions are in the Document Map, not the Writing Area. Top-level
creation uses `+ Top`; selected-section creation uses `+ Inside` and
`+ After`.
See [Structural Editing](structural-editing.md) for details.

## Editing

| Keys | Action |
|------|--------|
| Ctrl+Z | Undo the most recent edit |
| Ctrl+Y | Redo the most recently undone edit |
| Ctrl+Shift+Z | Redo (alternative binding) |

Undo and redo are the document's, in every text box that shows part of it:

- **Typing you have not saved yet** counts as one edit. **Ctrl+Z** takes all of it
  back, and **Ctrl+Y** brings it back. There is no word-by-word undo. If the
  typing cannot be applied (an unfinished number, say), nothing changes and the
  status bar says why.
- **Redo** does nothing while there is typing not yet saved: new typing ends what
  could be redone.
- The toolbar's **Undo** and **Redo** buttons and the same two commands in Quick
  Actions do exactly what the keys do.
- These keys work from the Writing Area, the Document Map, the cards, the toolbar,
  and when the keyboard is on no control. In the Search box, in Quick Actions, in
  a dialog or in the settings menu they do nothing.

## Search and Commands

| Keys | Action |
|------|--------|
| Ctrl+F | Open the search panel and put the cursor in its field. It never closes it: pressed again, it brings the cursor back to the field. **Esc** closes it (commits pending edit before opening) |
| Ctrl+P | Open / close Quick Actions |
| F1 | Help: Quick Actions, opened at the keys that work where you are |
| Ctrl+\` | Toggle the plain file text view (opens read-only; commits a pending edit before opening and before closing) |
| Ctrl+Shift+P | Toggle the Markdown preview pane (RFC-045) |

**Search panel** — open it from the header Search button, from Quick Actions or with **Ctrl+F**; all three
only open it, and put the cursor in its field. **Esc** closes it.
Type to search case-insensitively (headings and keys as well as text) across the
whole document or only the focused section and what is under it. Click a result to focus its section (in a JSON
file, its value). The panel closes when you open, create or reload a document;
opening it again shows your last search, run against the document now open.

**Quick Actions** — a list of every action, opened by the **Quick Actions** button in the toolbar (beside
Settings) or by **Ctrl+P**. Each action has a name, a line saying what it does, and its keys. Type to find an
action by its name, by what it does, or by its key (typing `ctrl+s` finds Save). An action that cannot run now is
still listed, dimmed, with the reason under it ("Open a file first."). With nothing typed, the list opens with
**Keys here**: the keys that work where you were. Click or press Enter on an action to run it.
**All keyboard shortcuts** lists every key, grouped by where it works.

**Hide Document Map** / **Show Document Map** — the **« Hide** button in the
map's header and, while the map is hidden, the **» Map** strip at the left edge
(Tab reaches it just before the Writing Area); or the same words in Quick Actions.
Showing the map with the strip puts the keyboard in the map. It has no shortcut of
its own yet.

## Text size and Settings

| Keys | Action |
|------|--------|
| Ctrl++ / Ctrl+= | Larger text: one size up of the sizes in Settings |
| Ctrl+- | Smaller text: one size down |
| Ctrl+0 | Normal text size |
| Ctrl+, | Open Settings |

Each press says the new text size in the status bar; at the largest or the smallest size it says so. The
**+** and **-** are the keys that print them, on any keyboard: on a US keyboard Ctrl++ is Ctrl+Shift+= (or Ctrl+=),
and on a German one it is the **+** key. Ctrl+0 is the **0** key; on a French keyboard, where that key prints
"à", it is the key at the right of 9.

**Settings** — the **Settings** button in the toolbar, or Ctrl+,. It changes the language, the text size, the
colors, the font for writing and more.

## Keys here

Quick Actions opens with the keys of the place you were in, and the ones that work everywhere. They are
information, not actions: they are listed in Quick Actions as a list, and here.

### Everywhere

| Key | Action |
|------|--------|
| Ctrl+Z | Undo takes back the typing not yet applied, as one step; Redo brings it back. |

### The overview

| Key | Action |
|------|--------|
| ↑ ↓ | Choose a card |
| Enter | Open the chosen card's section |
| Space | Open the chosen card, as Enter does |

### The Document Map

| Key | Action |
|------|--------|
| ↑ ↓ | Move between sections |
| ← → | Close or open a section's subsections |
| Home End | Go to the first or the last section |
| Enter | Open the section |

### While dragging a row in the Document Map

| Key | Action |
|------|--------|
| Esc | Cancel the drag; nothing is moved |

### The Writing Area

| Key | Action |
|------|--------|
| Esc | Go up one level (your typing is applied first) |
| Tab | Move on to the next control |

### The plain file text

| Key | Action |
|------|--------|
| Esc | Leave the plain file text |

### The search panel

| Key | Action |
|------|--------|
| Esc | Close the search panel |
| Ctrl+F | Put the cursor back in the search field |

## Tab and Focus Order

Pressing **Tab** moves through the toolbar buttons, the Document Map items,
and the main pane content in document order. All interactive elements are
reachable without a mouse.
