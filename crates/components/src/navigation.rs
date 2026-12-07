//! Back and Forward through the places the user has focused: one function for the keys, the
//! toolbar's buttons and Quick Actions (RFC-081 §8.2). Before, the keys and the buttons each
//! had their own, and Quick Actions had none.

use dioxus::prelude::*;
use omriss_ui::EditorSession;

use crate::draft_sync::{self, Before};

/// Which way along the history.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    Back,
    Forward,
}

/// Moves along the focus history. What is being typed is applied first (and the move is
/// refused, with its reason in the status, if it cannot be); a place that has gone is
/// skipped, and the status says so (RFC-019).
pub fn go(
    direction: Direction,
    mut session: Signal<EditorSession>,
    mut draft: Signal<String>,
    mut status: Signal<String>,
) {
    if !draft_sync::commit_and_resync(&mut session, &mut draft, &mut status) {
        return;
    }
    let before = Before::moving(&session);
    let _ = match direction {
        Direction::Back => session.write().back(),
        Direction::Forward => session.write().forward(),
    };
    let stale = session.write().prune_and_report();
    draft_sync::sync(&session, &mut draft, status, before);
    if stale {
        status.set("nav.stale_section".into());
    }
}
