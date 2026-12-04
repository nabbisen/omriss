//! Test support: there is no page. What would be sent to it is kept, in order, and the test
//! says what the page answered.

use std::cell::RefCell;

use dioxus::prelude::*;

use super::{Answer, Write, late, settled};

/// One thing sent to the page.
pub(crate) enum Sent {
    Write(u64, Write),
    Settle {
        draft: Signal<String>,
        field: u32,
        page: u32,
        to: u32,
        seen: u64,
    },
}

thread_local! {
    static SENT: RefCell<Vec<Sent>> = const { RefCell::new(Vec::new()) };
}

pub(super) fn send_write(seq: u64, write: &Write) {
    SENT.with_borrow_mut(|s| s.push(Sent::Write(seq, write.clone())));
}

pub(super) fn send_settle(draft: Signal<String>, field: u32, page: u32, to: u32, seen: u64) {
    SENT.with_borrow_mut(|s| {
        s.push(Sent::Settle {
            draft,
            field,
            page,
            to,
            seen,
        })
    });
}

/// What was sent since the last call.
pub(crate) fn take() -> Vec<Sent> {
    SENT.with_borrow_mut(std::mem::take)
}

impl Sent {
    /// The page answers a write.
    pub(crate) fn answer(&self, answer: Answer) {
        match self {
            Sent::Write(seq, _) => late::answered(*seq, answer),
            Sent::Settle {
                draft,
                field,
                page,
                to,
                seen,
            } => settled(*draft, *field, *page, *to, *seen, answer),
        }
    }

    pub(crate) fn write(&self) -> &Write {
        match self {
            Sent::Write(_, write) => write,
            Sent::Settle { .. } => panic!("a settle, not a write"),
        }
    }

    pub(crate) fn is_settle(&self) -> bool {
        matches!(self, Sent::Settle { .. })
    }
}
