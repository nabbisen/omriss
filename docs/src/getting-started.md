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
2. The left Document Map shows the document's sections.
3. Click a section to focus it. Refine its text in the Writing Area, then move on.
4. **Save** writes your original file back with only your edits applied.

## Settings

The **Settings** button on the toolbar (or *Settings* in Quick Actions) opens a dialog. What you choose there
is used and saved at once; there is no Apply. Esc closes it.

- **Language**: English, 日本語, or "Same as my computer".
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
