//! RFC-090 §8.1.2: late typing. A key was pressed after an action was decided and before
//! its write reached the page, so the page wrote nothing and answered with what the field
//! holds. Nothing typed is lost, and what happens to the action depends on its kind:
//!
//! * **a commit's own write** is skipped: the typing stays in the field and is the
//!   draft's, and the next commit adds what this one would have added;
//! * **a move** to other content stands: the typing is committed to the content it was
//!   made in, as an ordinary undoable edit, and the new content is shown, compared again;
//! * **an action on the history or the structure** is taken back exactly, the typing stays
//!   where it was made, and the status says that the action did not run.
//!
//! Writes can follow one another before the page has answered. Once one is refused, so is
//! every later one (their generation never arrives), and they are dealt with together,
//! when the last has answered: what the field held then is the latest.

use std::cell::{Cell, RefCell};

use dioxus::prelude::*;
use omriss_ui::{Checkpoint, CommittedText, EditorSession, HistoryStep, LateKeys, Place};

use super::{Answer, Write};
use crate::draft_sync;

/// The status after an action that was taken back (`omriss-ui`'s catalogs).
const NOT_RUN: &str = "status.action_not_run";
/// The status after late keys whose place had changed (§15).
const AT_END: &str = "status.late_keys_at_end";
/// The status after late keys that could not be placed and were not written (§16.1).
const NOT_MADE: &str = "status.late_keys_not_made";

/// What an action was, kept from before it was taken: [`sync`](crate::draft_sync::sync)
/// needs it to show the result, in case typing arrived meanwhile.
pub struct Before(Captured);

enum Captured {
    /// There is no draft field on screen, so there is nothing to type into.
    Nothing,
    Move(Place),
    Action(Box<Checkpoint>, HistoryStep),
    Replaced(Box<EditorSession>),
}

impl Before {
    /// Before moving to other content: a section, a value, Back, Forward, plain file text.
    pub fn moving(session: &Signal<EditorSession>) -> Self {
        Self::capture(|| Captured::Move(session.peek().place()))
    }

    /// Before an edit of the structure, a reload, or a redo: each one step of the history.
    pub fn editing(session: &Signal<EditorSession>) -> Self {
        Self::capture(|| Captured::Action(Box::new(session.peek().checkpoint()), HistoryStep::Undo))
    }

    /// Before an undo.
    pub fn undoing(session: &Signal<EditorSession>) -> Self {
        Self::capture(|| Captured::Action(Box::new(session.peek().checkpoint()), HistoryStep::Redo))
    }

    /// Before the document is replaced by another (Open, New): the whole session is kept.
    pub fn replacing(session: &Signal<EditorSession>) -> Self {
        Self::capture(|| Captured::Replaced(Box::new(session.peek().clone())))
    }

    fn capture(take: impl FnOnce() -> Captured) -> Self {
        Self(if super::has_field() {
            take()
        } else {
            Captured::Nothing
        })
    }

    /// The change this was, now that the action has been taken.
    pub(crate) fn into_change(
        self,
        session: Signal<EditorSession>,
        status: Signal<String>,
    ) -> Change {
        let kind = match self.0 {
            Captured::Nothing => return Change::commit(),
            Captured::Move(place) => Kind::Move(place),
            Captured::Action(checkpoint, step) => {
                let step = checkpoint.document_changed(&session.peek()).then_some(step);
                Kind::Action(checkpoint, step)
            }
            Captured::Replaced(old) => Kind::Replaced(old),
        };
        Change(Some(Moved {
            session,
            status,
            kind,
        }))
    }
}

/// What a write was made for.
pub(crate) struct Change(Option<Moved>);

/// A change of what the field shows, as opposed to a commit of it.
struct Moved {
    session: Signal<EditorSession>,
    status: Signal<String>,
    kind: Kind,
}

enum Kind {
    Move(Place),
    Action(Box<Checkpoint>, Option<HistoryStep>),
    Replaced(Box<EditorSession>),
}

impl Change {
    /// A commit's own write (or one with no field to protect).
    pub(crate) fn commit() -> Self {
        Self(None)
    }

    pub(super) fn session(&self) -> Option<Signal<EditorSession>> {
        self.0.as_ref().map(|m| m.session)
    }
}

/// A commit that left the field's text apart from the document (§14.3): what the field was committed
/// from, and the session it went to.
#[derive(Clone)]
struct Apart {
    field: u32,
    session: Signal<EditorSession>,
    status: Signal<String>,
    committed: CommittedText,
}

struct Entry {
    seq: u64,
    draft: Signal<String>,
    change: Change,
    apart: Option<Apart>,
    write: Write,
    answer: Option<Answer>,
    resent: u8,
}

thread_local! {
    static SEQ: Cell<u64> = const { Cell::new(0) };
    /// The writes the page has not answered, and those after a refused one.
    static CHAIN: RefCell<Vec<Entry>> = const { RefCell::new(Vec::new()) };
    /// The last commit, if it left the field apart: for the next write, which is of that field.
    static APART: RefCell<Option<Apart>> = const { RefCell::new(None) };
}

/// After every commit of a field's text: `text` is what was committed.
pub(crate) fn committed(session: Signal<EditorSession>, status: Signal<String>, text: &str) {
    let apart = super::on_screen().and_then(|field| {
        let committed = session.peek().committed_apart(text)?;
        Some(Apart {
            field: field.id,
            session,
            status,
            committed,
        })
    });
    APART.set(apart);
}

/// Sends a write and remembers what it was for.
pub(super) fn issue(draft: Signal<String>, change: Change, before: &str, write: Write) {
    let seq = SEQ.get() + 1;
    SEQ.set(seq);
    let sent = write.clone();
    let apart = APART
        .take()
        .filter(|a| a.field == write.field && a.committed.is_of(before));
    CHAIN.with_borrow_mut(|chain| {
        chain.push(Entry {
            seq,
            draft,
            change,
            apart,
            write,
            answer: None,
            resent: 0,
        });
    });
    super::send_write(seq, &sent);
}

/// The page answered write `seq`.
pub(super) fn answered(seq: u64, answer: Answer) {
    // A field that is on screen for omriss and not yet in the page: send it once more.
    if answer == Answer::Absent && resend(seq) {
        return;
    }
    if matches!(answer, Answer::Absent | Answer::Failed) {
        not_taken(seq, &answer);
    }
    let refused = CHAIN.with_borrow_mut(|chain| {
        let Some(entry) = chain.iter_mut().find(|e| e.seq == seq) else {
            return Vec::new();
        };
        entry.answer = Some(answer);
        // What was applied before the first refusal is done with.
        while chain.first().is_some_and(|e| {
            e.answer
                .as_ref()
                .is_some_and(|a| !matches!(a, Answer::Changed(_)))
        }) {
            chain.remove(0);
        }
        if chain.iter().any(|e| e.answer.is_none()) {
            Vec::new()
        } else {
            std::mem::take(chain)
        }
    });
    if !refused.is_empty() {
        resolve(refused);
    }
}

/// Write `seq` changed nothing in the page, and its generation never arrived there. A
/// field that is not in the page yet will be made without one.
fn not_taken(seq: u64, answer: &Answer) {
    CHAIN.with_borrow(|chain| {
        if let Some(Write {
            field, from, to, ..
        }) = chain.iter().find(|e| e.seq == seq).map(|e| &e.write)
        {
            let page = if *answer == Answer::Absent { 0 } else { *from };
            super::generation_not_taken(*field, *to, page);
        }
    });
}

fn resend(seq: u64) -> bool {
    let again = CHAIN.with_borrow_mut(|chain| {
        let entry = chain.iter_mut().find(|e| e.seq == seq)?;
        let on_screen = super::on_screen().is_some_and(|f| f.id == entry.write.field);
        if !on_screen || entry.resent >= 3 {
            return None;
        }
        entry.resent += 1;
        Some(entry.write.clone())
    });
    again.map(|write| super::send_write(seq, &write)).is_some()
}

/// The writes in `refused` were not made; the field held what the last answer says.
fn resolve(refused: Vec<Entry>) {
    let Some(held) = refused.iter().rev().find_map(|e| match &e.answer {
        Some(Answer::Changed(held)) => Some(held.clone()),
        _ => None,
    }) else {
        return;
    };
    let mut draft = refused[0].draft;
    let field = refused[0].write.field;
    // What the page's field still has: no refused write raised it.
    let generation = refused[0].write.from;
    // A field that was about to leave takes no more typing, and is leaving.
    let leaving = refused.iter().any(|e| e.write.seal);
    let mut refused = refused;
    let apart = refused[0].apart.take();
    let changes: Vec<Moved> = refused.into_iter().filter_map(|e| e.change.0).collect();
    let late = Late {
        draft,
        field,
        generation,
        leaving,
        held,
    };
    if let Some(apart) = apart {
        place_late_keys(apart, changes, late);
        return;
    }
    let Late { held, .. } = late;

    let Some((mut session, mut status)) = changes.first().map(|m| (m.session, m.status)) else {
        // Commits only: the typing stays in the field, and is the draft's.
        draft.set(held);
        super::settle(draft, field, generation);
        return;
    };

    // Where the typing was made.
    let mut origin = origin_of(&changes[0]);
    let (destination, taken_back) = take_back(&mut session, changes, &mut origin, |_, _| {});
    if taken_back {
        status.set(NOT_RUN.into());
    }

    let Some(destination) = destination else {
        // No move: the typing stays where it was made, and the field's text is the draft.
        draft.set(held);
        super::settle(draft, field, generation);
        return;
    };

    // The move stands: commit the typing where it was made, then show where it went.
    session.write().return_to(&origin);
    if let Err(key) = draft_sync::commit_text(&mut session, &held, status) {
        // It cannot be committed (an invalid number): stay where it was typed, as a
        // move with such a draft is refused.
        status.set(key.into());
        draft.set(held);
        super::settle(draft, field, generation);
        return;
    }
    session.write().return_to(&destination);
    let late = Late {
        draft,
        field,
        generation,
        leaving,
        held,
    };
    late.show(session, status, &origin, &destination);
}

/// A refused write's field, and what it holds.
struct Late {
    draft: Signal<String>,
    field: u32,
    generation: u32,
    leaving: bool,
    held: String,
}

impl Late {
    /// With the session at `destination`: shows it in the field, which still holds what was typed at
    /// `origin`, or has left the page.
    fn show(
        self,
        mut session: Signal<EditorSession>,
        status: Signal<String>,
        origin: &Place,
        destination: &Place,
    ) {
        let Self {
            mut draft,
            field,
            generation,
            leaving,
            held,
        } = self;
        let before = if leaving {
            Before::moving(&session)
        } else {
            // The same field, still showing what the typing was made in: compare with that.
            session.write().return_to(origin);
            let before = Before::moving(&session);
            session.write().return_to(destination);
            super::set_generation(field, generation);
            draft.set(held);
            before
        };
        draft_sync::sync(&session, &mut draft, status, before);
    }
}

/// Where the typing was made.
fn origin_of(first: &Moved) -> Place {
    match &first.kind {
        Kind::Move(place) => place.clone(),
        Kind::Action(checkpoint, _) => checkpoint.place().clone(),
        Kind::Replaced(old) => old.place(),
    }
}

/// Takes back what was done to the history and the structure, the latest first. `origin` is re-dated
/// for each action taken back, so that returning to it keeps Back and Forward (§16.2); `reverted` hears of each, with the checkpoint and the session as it now is. Returns
/// where the last move went (once what followed that move is taken back: not where an action that now
/// has not happened would have gone), and whether anything was taken back.
fn take_back(
    session: &mut Signal<EditorSession>,
    mut changes: Vec<Moved>,
    origin: &mut Place,
    mut reverted: impl FnMut(&Checkpoint, &EditorSession),
) -> (Option<Place>, bool) {
    let mut destination = None;
    let mut taken_back = false;
    while let Some(change) = changes.pop() {
        match change.kind {
            Kind::Move(_) => {
                destination.get_or_insert_with(|| session.peek().place());
            }
            Kind::Action(checkpoint, step) => {
                if session.write().revert(&checkpoint, step) {
                    taken_back = true;
                    origin.redate(checkpoint.revision(), session.peek().revision());
                    reverted(&checkpoint, &session.peek());
                }
            }
            Kind::Replaced(old) => {
                session.set(*old);
                taken_back = true;
            }
        }
    }
    (destination, taken_back)
}

/// §15: the commit before this write left the field apart from the document, so only the late keys
/// are written, and the field then shows the document as it is.
fn place_late_keys(apart: Apart, changes: Vec<Moved>, late: Late) {
    let Apart {
        field,
        mut session,
        mut status,
        mut committed,
    } = apart;
    let mut origin = changes
        .first()
        .map_or_else(|| session.peek().place(), origin_of);
    let (destination, taken_back) =
        take_back(&mut session, changes, &mut origin, |checkpoint, now| {
            committed = committed
                .clone()
                .rebased(checkpoint.revision(), now.revision());
        });
    let destination = destination.unwrap_or_else(|| origin.clone());
    session.write().return_to(&destination);
    let (placed, next) = session.write().apply_late_keys(&committed, &late.held);
    // Keys later still are the difference from what the field holds now.
    APART.set((!late.leaving).then_some(Apart {
        field,
        session,
        status,
        committed: next,
    }));
    late.show(session, status, &origin, &destination);
    // What became of the keys is said before "not done": it is the thing to act on.
    match placed {
        LateKeys::AtEnd => status.set(AT_END.into()),
        LateKeys::NotMade => status.set(NOT_MADE.into()),
        LateKeys::Placed | LateKeys::Nothing if taken_back => status.set(NOT_RUN.into()),
        LateKeys::Placed | LateKeys::Nothing => {}
    }
}

#[cfg(test)]
mod tests;
