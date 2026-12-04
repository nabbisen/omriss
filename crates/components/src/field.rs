//! RFC-090: while a field is on screen, its text belongs to the page.
//!
//! A `value:` attribute is written again by every render of its component, whenever it
//! differs from what the field holds by then; a render made before the newest keystroke
//! overwrote that keystroke and put the caret at the end (Task 031). So no render writes a
//! field's text:
//!
//! * a field is **created** with its text (`initial_value`, with a value that is frozen
//!   when the field is created: Dioxus writes `initial_value` again whenever it changes);
//! * while the user types, the draft follows the field through `oninput`, and nothing
//!   comes back;
//! * every other change of a draft is an **external write**, made on purpose, by
//!   [`show_text`].

use dioxus::prelude::*;
use omriss_core::normalize_to_lf;

use crate::input_ledger::digest_of;

/// Where the caret goes after an external write.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Caret {
    /// Where writing a field's text puts it: at the end, when the text differs.
    Moved,
    /// Where it was, clamped to the new length: for a commit, which only adds after what
    /// the user typed (RFC-084 §4.4).
    Kept,
}

/// Writes the text into the draft's field. The data comes through the eval channel
/// (RFC-060 §12): the text, the digest of the draft it replaces, and whether to keep the
/// caret. A field that is not in the page yet is created with the text instead.
///
/// A key pressed between the decision to write and the write is in the field, and the
/// draft has taken it: the write replaces both, so the field then reports what it holds,
/// as for typing, and the two agree.
const SHOW_SCRIPT: &str = concat!(
    include_str!("input_ledger/digest.js"),
    r#"
const [text, before, keep] = await dioxus.recv();
for (const field of document.querySelectorAll('[data-draft-area]')) {
  const held = field.value;
  const at = keep && field.tagName === 'TEXTAREA' && document.activeElement === field
    ? [field.selectionStart, field.selectionEnd, field.selectionDirection]
    : null;
  field.value = text;
  if (at) {
    const end = field.value.length;
    field.setSelectionRange(Math.min(at[0], end), Math.min(at[1], end), at[2] || 'none');
  }
  if (held !== field.value && omrissDigest(held) !== before) {
    field.dispatchEvent(new Event('input', { bubbles: true }));
  }
}
"#
);

/// A browser leaves the caret of a field created with a text at its start. Writing the
/// text, as omriss did before RFC-090, left it at the end, and typing must still land
/// there. Done as the field is inserted, before a key can reach it, once for each field.
const CREATED_SCRIPT: &str = r#"
(() => {
  if (window.__omrissFields) return;
  window.__omrissFields = true;
  const MARK = '[data-created-with-text]';
  const place = (field) => {
    if (field.__omrissPlaced) return;
    field.__omrissPlaced = true;
    const end = field.value.length;
    field.setSelectionRange(end, end);
  };
  const within = (node) => {
    if (node.matches(MARK)) place(node);
    node.querySelectorAll(MARK).forEach(place);
  };
  new MutationObserver((records) => {
    for (const record of records) {
      for (const node of record.addedNodes) if (node.nodeType === 1) within(node);
    }
  }).observe(document.body, { childList: true, subtree: true });
  within(document.body);
})();
"#;

/// Installs the page's side of the fields, once. The host calls it from its root
/// component.
pub fn use_field_script() {
    use_hook(|| {
        spawn(async move {
            let _ = document::eval(CREATED_SCRIPT);
        });
    });
}

/// **The one external write** (RFC-090 §3.2): the draft becomes `text`, and so does the
/// field that shows it. A command, not a comparison: it writes even if `text` is what was
/// shown before, because the field may hold something else by now.
///
/// For a change the field did not make itself: another section or value, undo and redo, a
/// reload, a structural edit, a commit that changed the text ([`show_committed`]). Each of
/// those is started by an action that has first committed pending typing through
/// RFC-088's gate.
pub fn show_text(draft: &mut Signal<String>, text: String, caret: Caret) {
    let before = digest_of(&normalize_to_lf(&draft.peek())).wire();
    draft.set(text.clone());
    shown::record(&text, caret);
    let eval = document::eval(SHOW_SCRIPT);
    let _ = eval.send((text, before, caret == Caret::Kept));
}

/// After a commit of `draft`: `committed` is what the document now holds. A commit that
/// only stored the text changes the draft's spelling at most (line endings), and the field
/// is left alone; one that changed the text a field shows is an external write.
pub fn show_committed(draft: &mut Signal<String>, committed: String) {
    if normalize_to_lf(&draft.peek()) == normalize_to_lf(&committed) {
        draft.set(committed);
    } else {
        show_text(draft, committed, Caret::Kept);
    }
}

#[cfg(not(test))]
mod shown {
    pub(super) fn record(_: &str, _: super::Caret) {}
}

/// Test support: the external writes made on this thread, in order.
#[cfg(test)]
pub(crate) mod shown {
    use std::cell::RefCell;

    use super::Caret;

    thread_local! {
        static SHOWN: RefCell<Vec<(String, Caret)>> = const { RefCell::new(Vec::new()) };
    }

    pub(super) fn record(text: &str, caret: Caret) {
        SHOWN.with(|s| s.borrow_mut().push((text.to_string(), caret)));
    }

    /// The writes since the last call.
    pub(crate) fn take() -> Vec<(String, Caret)> {
        SHOWN.with(|s| std::mem::take(&mut *s.borrow_mut()))
    }
}

#[cfg(test)]
mod tests;
