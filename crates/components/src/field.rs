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
//!
//! **A write never replaces typing omriss has not received** (§8.1). It is one page
//! script that compares and writes: it writes only if the field still holds what omriss
//! believes it holds, and otherwise writes nothing and answers with what the field does
//! hold ([`late`] decides what then). The page runs one script at a time, so no key can
//! come between the compare and the write.
//!
//! **Every field has an identity and a generation.** The script addresses the one field by
//! its identity. The generation is raised by every write that is applied, the page's input
//! reports carry it, and an input from before it ([`is_current`]) is late typing for what
//! the field showed before: it never enters the new draft.

use std::cell::RefCell;

#[cfg(not(test))]
use dioxus::dioxus_core::spawn_forever;
use dioxus::prelude::*;
use omriss_core::{DocumentFormat, FocusedContent, ValueKind, normalize_to_lf};
use omriss_ui::{EditorSession, ViewMode};
use serde::de::DeserializeOwned;

use crate::input_ledger::digest_of;

pub(crate) mod late;

use late::Change;

/// Where the caret goes after an external write.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Caret {
    /// Where writing a field's text puts it: at the end, when the text differs.
    Moved,
    /// Where it was, clamped to the new length: for a commit, which only adds after what
    /// the user typed (RFC-084 §4.4).
    Kept,
}

/// Which of the draft fields: each is a component of its own, so a view that shows another
/// kind has another element, and the one on screen now goes away.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Slot {
    Body,
    Raw,
    JsonText,
    JsonNumber,
    JsonGroup,
}

/// The kind of draft field the Writing Area shows for `session`, if it shows one. (The
/// preview and a group's closed text are the view's own: no field is on screen then.)
pub(crate) fn slot_of(session: &EditorSession) -> Option<Slot> {
    if session.is_raw() {
        return session.raw_editing().then_some(Slot::Raw);
    }
    if session.format() == DocumentFormat::Markdown {
        return matches!(session.view_mode(), ViewMode::Focus(_)).then_some(Slot::Body);
    }
    match session.focused_structured_content()? {
        FocusedContent::StructuredValue { value_kind, .. } => match value_kind {
            ValueKind::OnOff | ValueKind::NoValue => None,
            ValueKind::Text => Some(Slot::JsonText),
            _ => Some(Slot::JsonNumber),
        },
        FocusedContent::StructuredGroup { .. } => Some(Slot::JsonGroup),
        _ => None,
    }
}

// ── The draft fields on screen ─────────────────────────────────────────────

#[derive(Clone, Copy)]
struct Mounted {
    id: u32,
    slot: Slot,
    /// What the page's field has, or will have when the writes on their way are applied.
    generation: u32,
}

#[derive(Default)]
struct Fields {
    ids: u32,
    generations: u32,
    mounted: Vec<Mounted>,
    /// The input the page just reported is from before its field's generation.
    stale_input: bool,
    /// How many inputs of the current generation have arrived.
    inputs: u64,
}

thread_local! {
    // The UI runs on one thread. Nothing renders from this, so it is not a signal.
    static FIELDS: RefCell<Fields> = RefCell::new(Fields::default());
}

/// The identity of a draft field's element, for its `data-draft-field`. Called by each
/// component that holds one, which is on screen exactly as long as its element is.
pub(crate) fn use_draft_field(slot: Slot) -> u32 {
    let id = use_hook(|| {
        FIELDS.with_borrow_mut(|f| {
            f.ids += 1;
            let id = f.ids;
            f.mounted.push(Mounted {
                id,
                slot,
                generation: 0,
            });
            id
        })
    });
    use_drop(move || FIELDS.with_borrow_mut(|f| f.mounted.retain(|m| m.id != id)));
    id
}

/// The draft field on screen: omriss shows one at a time.
fn on_screen() -> Option<Mounted> {
    FIELDS.with_borrow(|f| f.mounted.last().copied())
}

/// Whether there is a draft field to protect.
pub(crate) fn has_field() -> bool {
    on_screen().is_some()
}

/// The page did not take the generation `sent` (it has no such field, or the script
/// failed): expect `page`, what it has, again. Otherwise every later input would be taken
/// for late typing.
fn generation_not_taken(id: u32, sent: u32, page: u32) {
    FIELDS.with_borrow_mut(|f| {
        if let Some(m) = f
            .mounted
            .iter_mut()
            .find(|m| m.id == id && m.generation == sent)
        {
            m.generation = page;
        }
    });
}

/// Gives the field `id` a generation, if it is still on screen.
fn set_generation(id: u32, generation: u32) {
    FIELDS.with_borrow_mut(|f| {
        if let Some(m) = f.mounted.iter_mut().find(|m| m.id == id) {
            m.generation = generation;
        }
    });
}

fn next_generation() -> u32 {
    FIELDS.with_borrow_mut(|f| {
        f.generations += 1;
        f.generations
    })
}

/// Whether an input of this field and generation is typing into what the draft holds now.
fn is_current(id: u32, generation: u32) -> bool {
    FIELDS.with_borrow(|f| {
        f.mounted
            .iter()
            .any(|m| m.id == id && m.generation == generation)
    })
}

/// The page reports an input before the input's own event (RFC-088), with the field and
/// its generation. Returns whether it is current; the event that follows is judged by it.
pub(crate) fn report_arrived(source: Option<(u32, u32)>) -> bool {
    let current = source.is_none_or(|(id, generation)| is_current(id, generation));
    FIELDS.with_borrow_mut(|f| f.stale_input = !current);
    current
}

/// Whether the input event that arrived now belongs in the draft.
pub(crate) fn input_arrived() -> bool {
    FIELDS.with_borrow_mut(|f| {
        let stale = std::mem::take(&mut f.stale_input);
        if !stale {
            f.inputs += 1;
        }
        !stale
    })
}

fn inputs() -> u64 {
    FIELDS.with_borrow(|f| f.inputs)
}

// ── The page's side ────────────────────────────────────────────────────────

/// How long the write script waits before it looks at the field: nothing, but in the
/// build that proves RFC-090 §8.1.4, where a key must land between the decision to write
/// and the write (`scripts/gui/build-late-typing.sh`).
const WRITE_DELAY_MS: u32 = 0;

/// Compares and writes (RFC-090 §8.1.1). The data comes through the eval channel
/// (RFC-060 §12). `from` and `to` are the field's generation before and after; `area` and
/// `line` are the digests of the text omriss believes it holds, as a text area and as a
/// one-line field would hold it. A field that is about to leave the page (`seal`) is not
/// written, and takes no more typing.
const WRITE_SCRIPT: &str = concat!(
    include_str!("input_ledger/digest.js"),
    include_str!("field/answer.js"),
    r#"
const [id, text, area, line, from, to, keep, seal, delay] = await dioxus.recv();
if (delay) await new Promise((resolve) => setTimeout(resolve, delay));
const field = Array.from(document.querySelectorAll('[data-draft-field]'))
  .find((f) => f.getAttribute('data-draft-field') === String(id));
if (!field) return answer('absent', '');
const held = field.value;
const generation = field.__omrissGeneration || 0;
if (seal) field.readOnly = true;
if (generation !== from || omrissDigest(held) !== (field.tagName === 'TEXTAREA' ? area : line)) {
  return answer('changed', held);
}
if (!seal) {
  const at = keep && field.tagName === 'TEXTAREA' && document.activeElement === field
    ? [field.selectionStart, field.selectionEnd, field.selectionDirection]
    : null;
  field.value = text;
  if (at) {
    const end = field.value.length;
    field.setSelectionRange(Math.min(at[0], end), Math.min(at[1], end), at[2] || 'none');
  }
}
field.__omrissGeneration = to;
return answer('applied', '');
"#
);

/// After a write that was refused: from here on the field's inputs are the draft's again,
/// and what it holds now is the draft.
const SETTLE_SCRIPT: &str = concat!(
    include_str!("field/answer.js"),
    r#"
const [id, to] = await dioxus.recv();
const field = Array.from(document.querySelectorAll('[data-draft-field]'))
  .find((f) => f.getAttribute('data-draft-field') === String(id));
if (!field) return answer('absent', '');
field.readOnly = false;
field.__omrissGeneration = to;
return answer('changed', field.value);
"#
);

/// A browser leaves the caret of a field created with a text at its start. Writing the
/// text, as omriss did before RFC-090, left it at the end, and typing must still land
/// there. Done as the field is inserted, before a key can reach it, once for each field.
///
/// **A field that comes back has its caret where it was** (RFC-080 §13 item 7; §5.4.9): the Preview and the plain
/// file text take the Writing Area's field away, and leaving them creates it again. The page remembers each draft
/// field's selection (by the kind of field, and the text it held), as the user moves it and as the field leaves,
/// and a field created with that same text takes it. With another text (the section was changed meanwhile) there
/// is no place that was, and it is at the end, as before.
#[doc(hidden)]
pub const CREATED_SCRIPT: &str = r#"
(() => {
  if (window.__omrissFields) return;
  window.__omrissFields = true;
  const MARK = '[data-created-with-text]';
  const DRAFT = 'textarea[data-draft-field]';
  const memory = new Map();
  const hash = (s) => {
    let h = 2166136261;
    for (let i = 0; i < s.length; i++) h = Math.imul(h ^ s.charCodeAt(i), 16777619);
    return (h >>> 0) + ':' + s.length;
  };
  const kind = (field) => field.tagName + '.' + field.className;
  const remember = (field) => {
    if (!field.matches(DRAFT)) return;
    memory.set(kind(field), {
      text: hash(field.value),
      start: field.selectionStart,
      end: field.selectionEnd,
      direction: field.selectionDirection,
    });
  };
  const place = (field) => {
    if (field.__omrissPlaced) return;
    field.__omrissPlaced = true;
    const end = field.value.length;
    const was = field.matches(DRAFT) ? memory.get(kind(field)) : null;
    if (was && was.text === hash(field.value) && was.end <= end) {
      field.setSelectionRange(was.start, was.end, was.direction || 'none');
    } else {
      field.setSelectionRange(end, end);
    }
  };
  const within = (node) => {
    if (node.matches(MARK)) place(node);
    node.querySelectorAll(MARK).forEach(place);
  };
  const leaving = (node) => {
    if (node.matches(DRAFT)) remember(node);
    node.querySelectorAll(DRAFT).forEach(remember);
  };
  for (const type of ['keyup', 'mouseup', 'input', 'focusin', 'select', 'selectionchange']) {
    document.addEventListener(type, (e) => {
      const target = e.target && e.target.matches ? e.target : document.activeElement;
      if (target && target.matches && target.matches(DRAFT)) remember(target);
    }, true);
  }
  new MutationObserver((records) => {
    for (const record of records) {
      for (const node of record.removedNodes) if (node.nodeType === 1) leaving(node);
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

/// What the page said of a write.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Answer {
    Applied,
    /// Nothing was written: this is what the field holds.
    Changed(String),
    /// The field is not in the page.
    Absent,
    /// The script did not answer.
    Failed,
}

impl Answer {
    /// What the write script and the settle script answered.
    #[cfg(not(test))]
    async fn read(eval: document::Eval) -> Self {
        answer_of(eval).await.map_or(Self::Failed, Self::from_page)
    }

    fn from_page((kind, held): (String, String)) -> Self {
        match kind.as_str() {
            "changed" => Self::Changed(held),
            "absent" => Self::Absent,
            _ => Self::Applied,
        }
    }
}

/// One write, as it is sent.
#[derive(Clone)]
pub(crate) struct Write {
    pub(crate) field: u32,
    pub(crate) text: String,
    pub(crate) area: String,
    pub(crate) line: String,
    pub(crate) from: u32,
    pub(crate) to: u32,
    pub(crate) keep: bool,
    pub(crate) seal: bool,
}

#[cfg(not(test))]
fn send_write(seq: u64, write: &Write) {
    let eval = document::eval(WRITE_SCRIPT);
    let w = write.clone();
    let _ = eval.send((
        w.field,
        w.text,
        w.area,
        w.line,
        w.from,
        w.to,
        w.keep,
        w.seal,
        WRITE_DELAY_MS,
    ));
    spawn_forever(async move {
        late::answered(seq, Answer::read(eval).await);
    });
}

/// Reads a script's answer and tells the script so: the other side of `field/answer.js`,
/// and **the one way a script's answer is read**. The word is sent whatever was read, so
/// that a script whose answer is not what was expected ends too.
///
/// The word is sent when the wait **ends, however it ends** (RFC-090 §10): an answer read, one
/// that failed, or the future dropped because the component that waited for it left the screen.
/// A script that has answered waits in the page for it, and would otherwise wait for ever.
/// (The eval's box is owned by the page's query slot, not by the component, so the word can
/// still be sent after the component is gone.)
pub(crate) async fn answer_of<T: DeserializeOwned>(
    eval: document::Eval,
) -> Result<T, document::EvalError> {
    let mut waiting = Waiting(eval);
    waiting.0.recv::<T>().await
}

/// A script that is waited on. Dropping it says the word that ends the script
/// (`field/answer.js`), so that no end of the wait leaves the script waiting.
struct Waiting(document::Eval);

impl Drop for Waiting {
    fn drop(&mut self) {
        let _ = self.0.send(true);
    }
}

#[cfg(not(test))]
fn send_settle(draft: Signal<String>, field: u32, page: u32, to: u32, seen: u64) {
    let eval = document::eval(SETTLE_SCRIPT);
    let _ = eval.send((field, to));
    spawn_forever(async move {
        let answer = Answer::read(eval).await;
        settled(draft, field, page, to, seen, answer);
    });
}

// ── The one external write ─────────────────────────────────────────────────

/// **The one external write** (RFC-090 §3.2): the draft becomes `text`, and so does the
/// field that shows it. A command, not a comparison with the new text: it writes even if
/// `text` is what was shown before, because the field may hold something else by now.
///
/// For a change the field did not make itself: another section or value, undo and redo, a
/// reload, a structural edit, a commit that changed the text ([`show_committed`]).
/// `change` is what to do if the field turns out to hold typing omriss has not received.
pub(crate) fn show_text(draft: &mut Signal<String>, text: String, caret: Caret, change: Change) {
    let before = draft.peek().clone();
    draft.set(text.clone());
    shown::record(&text, caret);
    let Some(field) = on_screen() else {
        // Nothing on screen holds a draft: a field made later is created with it.
        return;
    };
    let leaving = change
        .session()
        .is_some_and(|session| slot_of(&session.peek()) != Some(field.slot));
    write(*draft, field, &before, text, caret, leaving, change);
}

/// For a view that takes the draft's field away without another text to show (the
/// preview): compared like a write, so that typing which arrived meanwhile is not left in
/// a field that goes.
pub(crate) fn leave(draft: &mut Signal<String>, change: Change) {
    let before = draft.peek().clone();
    if let Some(field) = on_screen() {
        write(
            *draft,
            field,
            &before,
            before.clone(),
            Caret::Kept,
            true,
            change,
        );
    }
}

fn write(
    draft: Signal<String>,
    field: Mounted,
    before: &str,
    text: String,
    caret: Caret,
    seal: bool,
    change: Change,
) {
    let to = next_generation();
    set_generation(field.id, to);
    let area = digest_of(&normalize_to_lf(before)).wire();
    let line = digest_of(&before.replace(['\r', '\n'], "")).wire();
    let write = Write {
        field: field.id,
        text,
        area,
        line,
        from: field.generation,
        to,
        keep: caret == Caret::Kept,
        seal,
    };
    late::issue(draft, change, before, write);
}

/// After a commit of `draft`: `committed` is what the document now holds. A commit that
/// only stored the text changes the draft's spelling at most (line endings), and the field
/// is left alone; one that changed the text a field shows is an external write.
pub(crate) fn show_committed(draft: &mut Signal<String>, committed: String) {
    if normalize_to_lf(&draft.peek()) == normalize_to_lf(&committed) {
        draft.set(committed);
    } else {
        show_text(draft, committed, Caret::Kept, Change::commit());
    }
}

/// The field `id` holds the draft: ask the page for it, and take its inputs again. A newer
/// write, or an input that arrives meanwhile, is later than the answer. `page` is the
/// generation the page's field has.
fn settle(draft: Signal<String>, id: u32, page: u32) {
    if on_screen().is_none_or(|field| field.id != id) {
        return;
    }
    let to = next_generation();
    set_generation(id, to);
    send_settle(draft, id, page, to, inputs());
}

fn settled(mut draft: Signal<String>, id: u32, page: u32, to: u32, seen: u64, answer: Answer) {
    if !matches!(answer, Answer::Changed(_)) {
        generation_not_taken(id, to, page);
        return;
    }
    if let Answer::Changed(held) = answer
        && is_current(id, to)
        && inputs() == seen
    {
        draft.set(held);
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

// In tests there is no page: what would be sent is kept, and the test answers for it.
#[cfg(test)]
pub(crate) mod page_stand_in;
#[cfg(test)]
use page_stand_in::{send_settle, send_write};

#[cfg(test)]
mod tests;

#[cfg(test)]
mod waiting_tests;
