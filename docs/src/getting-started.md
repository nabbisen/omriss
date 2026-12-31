# Getting Started

## Install & run

Core logic builds with stable Rust 1.88+:

```sh
cargo build
cargo test
```

The desktop GUI uses the system WebView. On Linux, install the native
packages first:

```sh
sudo apt-get install libwebkit2gtk-4.1-dev libjavascriptcoregtk-4.1-dev \
                     libgtk-3-dev libxdo-dev libssl-dev
cargo run -p omriss
```

On Windows and macOS, `cargo run -p omriss` is enough.

Pass a file path as the first argument to open it immediately, the same way
"Open with…" from a file manager would:

```sh
cargo run -p omriss -- notes.md
```

## Your first session

1. **Open** a Markdown file from the toolbar, name one on the command line
   (see above), or just start typing in a new document and save it later.
2. The left Document Map shows the document's sections. In a narrow window, or at a large text size, it is a
   panel instead: a strip at the left edge (**Show Document Map**) opens it over the Writing Area, and Esc, F9,
   or choosing a section closes it.
3. Click a section to focus it. Refine its text in the Writing Area, then move on.
4. **Save** writes your original file back with only your edits applied.

## When the window is narrow or the text is large

Nothing is cut off at any text size; the window gives up what it can do without:

- **The toolbar is one row.** When there is not room for a button it leaves the toolbar, one whole button at a time:
  Forward, Back, Open recent, Save As, Redo, Search, Undo, Open, Save and, last, Settings. **Quick Actions**
  (Ctrl+P, or its button, which never leaves) lists every button that has left, first, under *Toolbar*, with its
  keys. So at the largest size in a small window you can still do everything: press Quick Actions, then the action.
- **The Document Map is a panel** (see *Your first session*) and does not squeeze the Writing Area.
- **Messages that wait** stand at the top of the Writing Area, above the text, with their buttons (Dismiss, Save As).
  The status bar has only the routine line.

## Pictures beside the words

Some buttons have a small picture **before** their word: a folder for **Open**, a disk for **Save**, curved arrows
for **Undo** and **Redo**, a magnifier for **Search**, a gear for **Settings**, an eye for **Preview**, and the
actions of the Document Map's rows (move, rename, delete). The word is always there beside it, and it is the word that
names the button: a picture never stands alone, and a button with no familiar picture has none (**Open recent**,
**Save As**, **Back** and **Forward** are words only). Quick Actions shows the same pictures as the buttons. The
pictures are drawn in the color of the word, so they follow the color choice in Settings and Windows' high-contrast
themes, and they grow with the text size. The set is Microsoft's Fluent UI System Icons (MIT licence; the licence is
in `THIRD-PARTY-LICENSES.md`).

## Open recent

**Open recent** on the toolbar (or *Open recent…* in Quick Actions) lists the files you opened last, newest
first, each with its name and the folder it is in. It is there while a document is open too, not only on the
start screen. Choosing a file opens it the way **Open** does: if you have unsaved changes, omriss asks first.
If recent files are not remembered (see Settings below), the list says so and takes you to the switch. The
size of the window, and whether it was maximized, are remembered too; its position is not.

## Settings

The **Settings** button on the toolbar (or *Settings* in Quick Actions) opens a dialog. What you choose there
is used and saved at once; there is no Apply. Esc closes it.

- **Language**: English, 日本語, or "Same as my computer".
- **Text size**: Normal (100%), Large (125%), Extra large (150%), Very large (175%) or Largest (200%), each shown
  at its own size. The text, the buttons and the spaces between them grow together, and you stay at the same
  place in what you are reading. The same keys and Quick Actions step through the sizes. omriss also follows
  your operating system's own text size, and the two multiply.
- **Colors**: "Same as my computer" (the default: it follows your computer's light or dark setting and its
  "more contrast" setting, and says which it is now), **Light**, **Dark**, **Light, high contrast** and **Dark,
  high contrast**. Each is shown in its own colors, so you see it before you choose it. The two high-contrast
  choices use stronger colors and edges (text is at least 7:1 against its background, where Light and Dark are
  at least 4.5:1). When Windows is in one of its contrast themes, those colors are used and omriss's own give
  way. The keyboard focus is always shown by a thick line with a second line inside it, in every choice.
- **Display** (closed until you open it; it says how many of its settings you have changed): the **font for
  writing** (Sans-serif, Serif or Monospace, each name written in its own font; fonts your computer already
  has, none are added) and the **line spacing** (Normal, Relaxed or Loose, each shown as a few lines at that
  spacing). They apply to the Writing Area, the plain file text and the raw editors, and follow the text size.
  Monospace and Normal are what omriss always used.
- **Line wrapping**: on by default, a long line continues on the next line. Off, a long line stays on one
  line and you scroll sideways to read it. This applies to the Writing Area, the plain file text and the
  value fields of a JSON or TOML document.
- **Recent files**: "Remember recently opened files" is on by default. Turning it off **also clears the
  list**: omriss asks first and says how many files it will forget (the files themselves are never touched),
  and from then on records no path and writes no list. "Clear the list" empties it and keeps remembering.
- **Reset to defaults** names the settings it will change and asks once. It never clears the recent files
  list.

After a clear, a turn-off or a reset, an **Undo** is offered in the dialog until you make another choice or
close it. A part of the dialog you leave open stays open the next time, and says how many of its settings
differ from the default.
