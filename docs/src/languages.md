# Languages

The GUI ships with **English** and **日本語 (Japanese)** catalogs and can be
switched at runtime from the toolbar. Missing translations fall back to
English, so the interface never shows an empty label.

**On startup**, omriss uses the language you last chose in Settings (the **Settings** button on the toolbar, or
*Settings* in Quick Actions). The dialog names each language in itself; "Same as my computer" follows the
computer's again. If you never chose one, omriss picks up your OS's preferred UI language automatically if it's
one of the ones above — Windows, Linux, and macOS alike — and falls back to English
otherwise, so nothing changes for anyone who has never chosen. Choosing a language
is remembered in omriss's settings file (see [Source Preservation](source-preservation.md));
if that file names a language this version does not have, omriss says it set the
language back to following your computer.

Your *documents* are never translated or transformed: language settings only
affect the GUI chrome.
