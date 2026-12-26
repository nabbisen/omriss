# Privacy Policy

**Effective:** 2026-12-26

## 1. Summary

omriss is a local-first desktop editor. It has no account, no telemetry, no
analytics, no crash reporting, no advertising, and no update check. It sends
nothing about you or your documents anywhere.

There is one exception, and it is the only one: a Markdown document that links
to a remote image can load that image in the preview, but only after you press
**Load remote images**. Until you do, nothing is requested. See §4.

## 2. Information we collect

**None.** omriss collects no personal information, and transmits no information
to us or to any third party. There is no server to send it to.

## 3. Information stored on your device

omriss stores two things locally, and only locally:

- **Your preferences** — colors, text size, the font for writing, line spacing, line wrap, whether the Document Map is
  shown, the language you chose (if you did), whether recently opened files are
  remembered, which parts of the Settings dialog you left open, and the size of
  the window and whether it was maximized (not where it is on the screen).
- **Your recently opened files** — their full paths, so the list can be shown
  when you reopen the app. These paths may include your user name and your
  document names. **You can turn this off:** in Settings, under Recent files,
  switch "Remember recently opened files" off. omriss then clears the list
  (it asks first, and says how many files it will forget), records no path from
  then on, and the list in the settings file is empty. "Clear the list" there
  empties the list and keeps remembering.
- **What your system keeps itself.** The window you choose a file in (Open, Save as) is your
  system's own, and your system may keep its own list of recent files, whatever omriss's
  setting says. omriss does not control it and cannot clear it. On Windows, that is
  Recent items (`%APPDATA%\Microsoft\Windows\Recent`) and the list in the file window itself;
  on macOS, Recents in the file window and in the Apple menu; on Linux, the desktop's recent
  files (for GTK and GNOME, `~/.local/share/recently-used.xbel`). Clear them with the system's
  own settings.

Both live in a single plain-text file on your own device:

| Platform | Location |
|---|---|
| Windows | `%APPDATA%\omriss\settings.toml` |
| Linux | `~/.config/omriss/settings.toml` |
| macOS | `~/Library/Application Support/omriss/settings.toml` |

You can delete that file at any time. omriss will start again with its defaults
and an empty recent-files list. If omriss could not read the file, it keeps the old
one beside it as `settings.toml.bak` (or `settings.toml.bak.2` and so on, if that
happens again before you close omriss) and tells you; those copies hold the same
paths, **and clearing the list or turning remembering off does not change them**, so
delete them too if you want them gone. Nothing is kept anywhere else.

Documents you edit are read from, and written to, exactly the paths you choose.
omriss never copies them elsewhere and never scans your filesystem.

## 4. Remote images in Markdown preview

A Markdown document can contain an image that lives on another computer:
`![alt](https://example.com/image.png)`. Loading it makes your computer request it
from that server, and the server sees your IP address and that something
requested the image. This matters for documents you did not write: someone can
use a remote image to learn when you opened their document.

**omriss does not load remote images until you ask.** When you open the preview,
a remote image is shown as a box that says "Remote image not loaded", with the
image's description and its address as plain text. At the top of the preview a
notice says how many remote images are waiting, so that no one can tell you
opened the document, and offers **Load remote images**. Press it and the
document is shown as written.

- **Which build does what.** The builds that have network access (the downloads for Windows, macOS and Linux)
  load a remote image only after you press **Load remote images**, as above. The Flatpak build is given no network
  permission at all, so it cannot load a remote image whatever you press: its preview says so, with how many images
  are not shown, and has no button. In every build nothing is requested before you ask.
- The choice belongs to the document you have open, for this session only. When
  you open another document, or the same one again, remote images wait again.
- The choice is not stored anywhere. omriss keeps no list of documents you
  trust: such a list would itself be a record of what you read.
- Images next to your document, written as a relative path
  (`![alt](pictures/photo.png)`), are not remote and are not affected.
- Links are not images. A link is only followed when you follow it.

What omriss does *not* do:

- HTML written directly in a document is never rendered, only shown as text, so
  it cannot load anything.
- Link and image addresses using schemes other than `http`, `https`, `mailto`
  or a relative path are discarded.
- The plain file text view never loads anything remote.

## 5. File and system access

omriss requests the `runFullTrust` capability on Windows because it is an
ordinary desktop application that reads and writes files you select. All file
handling happens on your device.

omriss displays its interface using the web-view component supplied by your
operating system — WebView2 on Windows, WebKit on Linux, WKWebView on macOS.
That component is part of your operating system and is governed by your OS
vendor's own privacy terms, not by this policy.

## 6. Children's privacy

omriss collects nothing from anyone, including children.

## 7. Contact

For questions about this policy, or anything else, please open an issue at
<https://github.com/nabbisen/omriss/issues>.

To report a security vulnerability, please use the private channel described in
[SECURITY.md](SECURITY.md) rather than a public issue.

## 8. Changes to this policy

If this policy changes, the revised version will be published in this
repository and the **Effective** date above will be updated. Material changes
will also be noted in `CHANGELOG.md`.
