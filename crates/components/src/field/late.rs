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
use omriss_ui::{Checkpoint, EditorSession, HistoryStep, Place};

use super::{Answer, Write};
use crate::draft_sync;

/// The status after an action that was taken back (`omriss-ui`'s catalogs).
const NOT_RUN: &str = "status.action_not_run";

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

struct Entry {
    seq: u64,
    draft: Signal<String>,
    change: Change,
    write: Write,
    answer: Option<Answer>,
    resent: u8,
}

thread_local! {
    static SEQ: Cell<u64> = const { Cell::new(0) };
    /// The writes the page has not answered, and those after a refused one.
    static CHAIN: RefCell<Vec<Entry>> = const { RefCell::new(Vec::new()) };
}

/// Sends a write and remembers what it was for.
pub(super) fn issue(draft: Signal<String>, change: Change, write: Write) {
    let seq = SEQ.get() + 1;
    SEQ.set(seq);
    let sent = write.clone();
    CHAIN.with_borrow_mut(|chain| {
        chain.push(Entry {
            seq,
            draft,
            change,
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
    let mut changes: Vec<Moved> = refused.into_iter().filter_map(|e| e.change.0).collect();

    let Some((mut session, mut status)) = changes.first().map(|m| (m.session, m.status)) else {
        // Commits only: the typing stays in the field, and is the draft's.
        draft.set(held);
        super::settle(draft, field, generation);
        return;
    };

    // Where the typing was made.
    let origin = match &changes[0].kind {
        Kind::Move(place) => place.clone(),
        Kind::Action(checkpoint, _) => checkpoint.place().clone(),
        Kind::Replaced(old) => old.place(),
    };

    // Take back what was done to the history and the structure, the latest first. Where the
    // last move went is where the view is once what followed that move is taken back: not
    // where an action that now has not happened would have gone.
    let mut destination = None;
    let mut taken_back = false;
    while let Some(change) = changes.pop() {
        match change.kind {
            Kind::Move(_) => {
                destination.get_or_insert_with(|| session.peek().place());
            }
            Kind::Action(checkpoint, step) => {
                taken_back |= session.write().revert(&checkpoint, step);
            }
            Kind::Replaced(old) => {
                session.set(*old);
                taken_back = true;
            }
        }
    }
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
    if let Err(key) = draft_sync::commit_text(&mut session, &held) {
        // It cannot be committed (an invalid number): stay where it was typed, as a
        // move with such a draft is refused.
        status.set(key.into());
        draft.set(held);
        super::settle(draft, field, generation);
        return;
    }
    session.write().return_to(&destination);
    if !leaving {
        // The same field, still showing what the typing was made in: compare with that.
        session.write().return_to(&origin);
        let before = Before::moving(&session);
        session.write().return_to(&destination);
        super::set_generation(field, generation);
        draft.set(held);
        draft_sync::sync(&session, &mut draft, status, before);
    } else {
        let before = Before::moving(&session);
        draft_sync::sync(&session, &mut draft, status, before);
    }
}

#[cfg(test)]
mod tests;
