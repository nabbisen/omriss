//! Undo and redo are the application's (0.18.0 D.1).
//!
//! A WebView has an undo of its own for text boxes. Left to run after the application's,
//! it took back some of the typing in the box, the box reported that as typing, and the
//! next save wrote a value nobody chose. So it never runs:
//!
//! * Ctrl+Z, Ctrl+Y and Ctrl+Shift+Z (Cmd on macOS) are always `preventDefault`ed, by
//!   whichever of the three handlers sees them: the document's surfaces
//!   ([`DocumentSurfaces`]), everything else under the root
//!   ([`crate::RootKeysEndHere`]), and the root itself.
//! * They undo or redo the document only from its own surfaces (the toolbar among
//!   them, 0.18.0 E.1), or the root. From anywhere else (the Search field, Quick
//!   Actions, a dialog) they do nothing.
//! * There is one way to undo and to redo, [`act_on_history`]: the keys, the toolbar's
//!   buttons and Quick Actions all call it.
//! * [`NO_ENGINE_HISTORY_HEAD`] covers what no key handler can: a key pressed with focus
//!   on nothing, another binding, a menu.

use dioxus::prelude::*;
use keyboard_types::{Code, Modifiers};
use omriss_ui::EditorSession;

use crate::draft_sync::{Before, commit_or_block, is_pending, sync};

/// What the page's `<head>` is given beside [`crate::STARTUP_HEAD`]: the engine's own
/// undo and redo are cancelled however they were asked for. The engine's history belongs
/// to the page, not to the focused box, so there is no box where it is safe.
pub const NO_ENGINE_HISTORY_HEAD: &str = "<script>addEventListener('beforeinput', function (e) { if (e.inputType === 'historyUndo' || e.inputType === 'historyRedo') e.preventDefault(); }, true);</script>";

/// What one of the history keys asks for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HistoryKey {
    /// Ctrl+Z.
    Undo,
    /// Ctrl+Y, Ctrl+Shift+Z.
    Redo,
}

/// The history key a chord is, if any. `ctrl` already folds in Cmd/Meta.
pub fn history_key(code: Code, ctrl: bool, shift: bool, alt: bool) -> Option<HistoryKey> {
    if !ctrl || alt {
        return None;
    }
    match code {
        Code::KeyZ if !shift => Some(HistoryKey::Undo),
        Code::KeyZ => Some(HistoryKey::Redo),
        Code::KeyY if !shift => Some(HistoryKey::Redo),
        _ => None,
    }
}

/// [`history_key`] of a keyboard event.
pub(crate) fn history_key_of(data: &KeyboardData) -> Option<HistoryKey> {
    let held = data.modifiers();
    history_key(
        data.code(),
        held.intersects(Modifiers::CONTROL | Modifiers::META),
        held.contains(Modifiers::SHIFT),
        held.contains(Modifiers::ALT),
    )
}

/// Whether an event is one of the history keys: the root asks, to prevent the engine's
/// undo for a key pressed on the root itself.
pub fn is_history_key(data: &KeyboardData) -> bool {
    history_key_of(data).is_some()
}

/// Undoes or redoes the document: for a history key, a toolbar button or Quick Actions.
///
/// With typing not yet applied, Undo first applies it as one step and then undoes that
/// step: the box returns to the last applied text and Redo brings the typing back. If
/// applying is refused (stale, invalid, or an input that has not arrived), nothing
/// changes and the status says why. Redo with typing not yet applied does nothing and
/// says nothing: new typing ends the redo history, here as anywhere.
pub fn act_on_history(
    key: HistoryKey,
    mut session: Signal<EditorSession>,
    mut draft: Signal<String>,
    mut status: Signal<String>,
) {
    let pending = is_pending(&session, &draft);
    match key {
        HistoryKey::Undo => {
            if pending {
                let before = session.peek().revision();
                if !commit_or_block(&mut session, &mut draft, &mut status) {
                    return;
                }
                // Nothing was applied: then there is no step of it to undo, and the
                // step before it is not what was asked for.
                if session.peek().revision() == before {
                    sync(&session, &mut draft, status, Before::moving(&session));
                    return;
                }
            }
            let before = Before::undoing(&session);
            if session.write().undo().is_ok() {
                sync(&session, &mut draft, status, before);
            }
        }
        HistoryKey::Redo => {
            let before = Before::editing(&session);
            if !pending && session.write().redo().is_ok() {
                sync(&session, &mut draft, status, before);
            }
        }
    }
}

/// `keydown` on a document surface: a history key acts here and goes no further.
pub(crate) fn surface_keydown(
    event: &Event<KeyboardData>,
    session: Signal<EditorSession>,
    draft: Signal<String>,
    status: Signal<String>,
) {
    if let Some(key) = history_key_of(&event.data()) {
        event.prevent_default();
        event.stop_propagation();
        act_on_history(key, session, draft, status);
    }
}

/// The element that holds the document's surfaces below the toolbar: the Document Map
/// (or its strip), the Writing Area, the overview and the preview. The history keys act
/// when they come from inside it, and go no further. The toolbar does the same itself.
#[component]
pub fn DocumentSurfaces(
    class: String,
    session: Signal<EditorSession>,
    draft: Signal<String>,
    status: Signal<String>,
    children: Element,
) -> Element {
    rsx! {
        div {
            class: "{class}",
            onkeydown: move |event| surface_keydown(&event, session, draft, status),
            {children}
        }
    }
}
