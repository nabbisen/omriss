# Architecture

This page documents the omriss system architecture: how state flows between
crates, where renders are triggered, and which components own which data.

---

## Crate Boundaries (RFC-001)

```
omriss-core        pure Rust, no UI dependency
    ↓
omriss-ui          pure Rust, no Dioxus dependency
    ↓
omriss-components  Dioxus components, no platform dependency
    ↓
omriss             the desktop host (window, files, settings)
```

**omriss-core** owns the canonical document model: the source text buffer,
the derived outline index, all edit operations including undo/redo, the
Markdown-to-HTML preview renderer, and structural editing operations. It
has no knowledge of windows, signals, or the file system.

**omriss-ui** owns editor session state: the current view mode (overview vs
focus), focus history, search, the command registry, document statistics,
sibling navigation helpers, and the file text profile. It depends on
`omriss-core` but not on Dioxus. Its types are testable with `cargo test`
on any host.

**omriss-components** owns the Dioxus components — the toolbar, Document Map,
Writing Area, dialogs and status bar — and the one piece of shared draft logic
they need (`draft_sync`). It depends on `omriss-ui` and Dioxus, and on nothing
that needs a platform: no file system, no dialogs, no settings, no window. That
is enforced by the compiler and checked by building it for
`wasm32-unknown-unknown`. It is not published (RFC-075). The left Document Map
is rendered by `DocumentMapPane` from the format-neutral
`EditorSession::document_map_nodes()` view model.

**omriss** is the desktop host. It owns the window and system WebView, file
I/O and dialogs, keyboard handling, app settings (recent files, preferences),
and the signal graph that connects the components to an `EditorSession`. It has
no business logic; it maps user gestures to `EditorSession` method calls.

## Testing approach

Because the RFC-001 boundary keeps all business logic in `omriss-core`
and `omriss-ui` (neither depends on Dioxus), the test suite is plain Rust
`#[test]` functions exercising those two crates directly — no Dioxus test
harness is required. The Dioxus guide's component/hook/end-to-end testing
styles are deliberately *not* used: there are no custom hooks to test,
HTML-snapshot component tests would be brittle against routine markup
changes, and Playwright end-to-end testing targets web builds rather than
this desktop WebView shell. The only app-package logic that warrants
its own tests is the pure, framework-independent code that happens to live
there — the dispatcher's source rules (`dispatch.rs`) and the
recent-files list management (`AppSettings::push_recent`).

---

## Render Boundary (RFC-033)

The most important performance contract in the system:

> **Typing a character in the Writing Area must not cause the Document Map
> or breadcrumb to re-render.**

This is enforced by signal ownership:

| State | Signal owner | Update trigger |
|-------|-------------|----------------|
| Document source + outline | `session: Signal<EditorSession>` | commit / open / save / structural op |
| Current draft body | `draft: Signal<String>` | every keystroke |
| Status message | `status: Signal<String>` | operation result |
| Selected overview card | `selected_card: Signal<usize>` | keyboard nav |
| Active locale | `locale: Signal<Locale>` | header Settings language switcher |
| Search open | `search_open: Signal<bool>` | header Search / Ctrl+F |
| Palette open | `palette_open: Signal<bool>` | Ctrl+P |
| Preview open | `preview_open: Signal<bool>` | Ctrl+Shift+P / button |
| Modal state | `modal: Signal<Modal>` | operation guard |
| Recent files | `recent_files: Signal<Vec<String>>` | file open success |
| Last saved mtime | `saved_mtime: Signal<Option<SystemTime>>` | save success |

The `draft` signal is **local** — it never enters `session` until the user
commits (blur, save, navigation). Components that only read `session` (the
Document Map, the breadcrumb, the status bar) are therefore not dirtied by
keystrokes.

The `session` signal is written **once per committed edit**, not per
keystroke. This is the main debounce boundary (RFC-032).

---

## Text Fields (RFC-090)

**While a field is on screen, its text belongs to the page.** A `value:` attribute is
written again by every render of its component, so a render made before the newest
keystroke would overwrite it. So:

- A field is created with its text: `initial_value`, bound to a text frozen when the field
  is created (Dioxus writes `initial_value` again whenever it changes), and marked
  `data-created-with-text`, by which the page puts its caret at the end.
- While the user types, the draft follows the field through `oninput`. Nothing comes back.
- Every other change of the draft goes through `field::show_text`, which writes the draft
  and the field. `field::show_committed` calls it only when a commit changed the text.

Source tests refuse a `value:` on a field that takes text, and a draft set anywhere else.

### A write never replaces typing omriss has not received

The write is one page script that compares and writes: it writes only if the field still
holds what omriss believes it holds. Every draft field has an identity
(`data-draft-field`) and a generation, raised by every write that is applied; the page's
input reports carry both, and an input from before the generation never enters the new
draft. A field that is about to leave the page is made read-only by the same script.

A script that answers stays until omriss says it has the answer (`field/answer.js`): the
page can collect a finished script's channel within milliseconds, and Dioxus then drops
the query with the answer unread.

When a write is refused (`field/late.rs`):

- **a commit's own write** is skipped: the typing stays and is the draft's;
- **a move** stands: the typing is committed where it was typed, and the new content is
  shown, compared again;
- **an action on the history or the structure, or another document**, is taken back
  (`omriss-ui`'s `session/revert.rs`), and the status says it did not run.

Writes made before the page has answered are dealt with together, when the last has
answered. `scripts/gui/regress-late-typing.sh` checks each case in the running
application.

---

## Re-index Lifecycle (RFC-032)

```
User types in textarea
    → draft.set(new_value)          ← local signal only; no re-index, nothing written back

User blurs / saves / navigates
    → session.write().commit_focused_body(snapshot, draft)
        → document.replace_section_body(…)
            → apply_replacement(range, new_text)
                → re-index (full, synchronous)
                → increment revision
                → record undo entry
    → show_committed(draft, text)   ← the field is written only if the commit changed the text
```

Re-indexing is **synchronous and full** for M7. The document is small enough
that this is imperceptible for typical writing sessions. If profiling reveals
latency on large documents (> 10 000 words), the next step is an incremental
parser — see RFC-032 §4 for the criteria.

---

## State Ownership in Components

| Component | Reads | Writes |
|-----------|-------|--------|
| `Toolbar` | session (dirty/file), locale | via callbacks (open/save) |
| `DocumentMapPane` | session (document_map_nodes), locale, draft | session (focus/structure), draft sync |
| `OverviewPane` | session (children), locale | session (via focus), draft |
| `FocusedContentPane` | session (snapshot), locale, draft, preview_open | draft (every key), session (content commit), preview_open (toggle) |
| `PreviewPane` | session (preview HTML, remote-image count and choice), locale | on_close callback; session (`load_remote_images`) |
| `Breadcrumb` | session (path), locale, draft | session (jump) |
| `SearchPanel` | session (search), locale | session (navigate result) |
| `CommandPalette` | locale | via on_execute callback |
| `StatusBar` | session (dirty/file), locale, status | via on_save_as callback |
| `WelcomeScreen` | locale, recent_files | via on_open/on_new/on_open_recent callbacks |

**Anti-patterns to avoid** (RFC-033 §4):
- Passing `session.read().source()` as a prop to a component that renders per keystroke.
- Computing the full Document Map in a closure that runs on every `draft` change.
- Storing duplicate copies of the document tree in additional signals.
- Calling `session.write()` from inside a `draft` signal watcher.

---

## Undo/Redo Model (RFC-044)

All edit operations — including structural ones — go through
`Document::apply_replacement`. This method records an `EditRecord` capturing
the replaced byte range, the old text, and the new text. Undo restores the
old text via another `apply_replacement` call, giving byte-exact restoration.

Structural moves record a full-document replacement (range `[0, source.len())`)
so the before/after source can be diffed exactly by the undo machinery.

---

## Accessibility Architecture (RFC-027..030)

The component-to-landmark mapping. Every landmark has an accessible name from
the catalog, in both languages, in every view; a test mounts each view and
fails for a landmark without one.

| HTML element | Component | Accessible name |
|---|---|---|
| `<header role="toolbar">` | `Toolbar` | "Toolbar" |
| `<aside>` | `DocumentMapPane` | "Document Map" |
| `<main>` | `WelcomeScreen`, `OverviewPane`, `FocusedContentPane`, `RawSourceView`, `UnreadablePane` | "Writing Area", always — the section's own name is its heading, inside |
| `<nav>` | `Breadcrumb` | "Section path" |
| `<footer>` | `StatusBar` | "Status bar"; its routine line is a live region |
| a `div` at the top of each `<main>` | `MessageRegion` | messages that wait for the reader (a failed save, the structure notice, the settings notices), newest first, each with its Dismiss; plain rows, not live (RFC-080 §15.1 item 4). The Map panel starts where it ends (`message_room.js`), so no message is covered (§15.10) |
| a `div.announcer`, out of sight, after the page | `MessageProvider` | an alert region and a status region that are in the page whatever the view, empty until a message arrives; each arrival is one element added to the one that was there, so it is announced once, when it arrives, and not again when the view changes (RFC-080 §15.10). On Linux the shell also says each arrival once from the window's own accessible object (`shell/speak.rs`, ATK `notification`), because the web view sends no live-region text to assistive technology (RFC-080 §15.11) |

The routine status line is `aria-live="polite"`. A message that waits (a failure, the
structure notice, a settings notice) is announced by the announcer, not by its row: an
alert for failures and settings notices, so that screen readers interrupt for them, and a
status for the structure notice, but not for routine saves.

The Writing Area textarea receives `autofocus` when the component mounts
(RFC-028). Programmatic focus management beyond this is constrained by the
WebView platform; future work may use `use_eval` to call
`element.focus()` in JavaScript.
