//! The save, off the window's thread (RFC-093 §4).
//!
//! A save is **one job**: the check that the file is still what the document was made from, then the durable write.
//! It runs in `tokio::task::spawn_blocking`, and a task `spawn`ed on the window's thread awaits it. Everything that
//! touches the session or the screen happens in the continuation, on the window's thread: the job is given its
//! path, text, profile and stamp **by value** and gives back a result, and nothing else.
//!
//! * **One job at a time** (§4.3). A Save or Save As asked for during a job is remembered (one: a Save As replaces a
//!   Save, and a Save behind a Save As adds nothing, §5) and runs when the job ends, through the whole path again. Open, New, Open recent and Reload wait for it and
//!   then run as they would (the last one asked). A job that does not end in "Saved" drops the remembered save.
//! * **The saved text is what was written** (§4.2): the job carries the document's text and revision, and the
//!   continuation marks *that* saved. What was typed meanwhile stays unsaved.
//! * **A close waits** (§4.5): `wait_for_saves` blocks the close handler, which runs on the window's thread before
//!   the process ends, until no job is in flight (at most 30 s). The job itself is on another thread and needs
//!   nothing from the window's thread to end.
//! * **"Saving…"** is said only when a job has run for 250 ms (§4.4).

use std::io;
use std::path::Path;
use std::sync::{Condvar, Mutex, MutexGuard};
use std::time::Duration;

use dioxus::prelude::*;

use crate::file::durable_write::{self, Durability};
use crate::file::file_dialog::{self, JobResult, SaveJob, SaveOutcome};
use crate::shell::actions::{
    handle_load, handle_new, handle_new_guarded, handle_open_guarded, handle_reload,
};
use crate::shell::app_ctx::{AppCtx, Modal, commit_pending, has_unsaved};
use crate::shell::open_recent::open_recent_path;
use crate::shell::save_outcome::{Written, apply_save_outcome};

/// How the bytes get to the disk. A function pointer, so that the job is `Send` and a test can slow a write down.
pub(crate) type WriteFn = fn(&Path, &[u8]) -> io::Result<Durability>;

/// How long a job runs before the status line says "Saving…" (RFC-093 §4.4). A save on a fast disk shows nothing new.
pub(crate) const SAYING_AFTER: Duration = Duration::from_millis(250);

/// How long a close waits for a save that is running (RFC-093 §4.5).
pub(crate) const CLOSE_WAITS: Duration = Duration::from_secs(30);

/// What was asked for during a job and has to wait for it (RFC-093 §4.3).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Deferred {
    Open,
    New,
    OpenRecent(String),
    Reload,
}

/// What the window knows of its save: at most one job in flight, at most one save remembered for after it.
#[derive(Clone)]
pub(crate) struct Saving {
    in_flight: bool,
    /// A Save (`false`) or a Save As (`true`) asked for during the job.
    follow_up: Option<bool>,
    /// Open, New, Open recent or Reload asked for during the job.
    deferred: Option<Deferred>,
    /// The dialog that asked for this save ("Save, then Open"), hidden while it runs: what goes on from the
    /// continuation, or comes back when the save did not happen.
    then: Option<Modal>,
    pub(crate) write: WriteFn,
}

impl Default for Saving {
    fn default() -> Self {
        Self {
            in_flight: false,
            follow_up: None,
            deferred: None,
            then: None,
            write: durable_write::write_durably,
        }
    }
}

// ── the close waits ──────────────────────────────────────────────────────────

/// How many jobs are running, for a close that has to wait for them. A `std` condvar, not a signal: the close handler
/// is on the window's thread and the job on another, and a signal can be written only from the window's.
struct Gate {
    running: Mutex<usize>,
    ended: Condvar,
}

impl Gate {
    const fn new() -> Self {
        Self {
            running: Mutex::new(0),
            ended: Condvar::new(),
        }
    }

    fn count(&self) -> MutexGuard<'_, usize> {
        // A job that panicked left the count right (its guard drops while unwinding): the lock is still good.
        self.running.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn enter(&'static self) -> Running {
        *self.count() += 1;
        Running(self)
    }

    /// Blocks until no job is running, for at most `limit`. `false`: the limit came first.
    fn wait(&self, limit: Duration) -> bool {
        let guard = self.count();
        let (guard, _) = self
            .ended
            .wait_timeout_while(guard, limit, |running| *running > 0)
            .unwrap_or_else(|e| e.into_inner());
        *guard == 0
    }
}

/// A job that is running: dropped when it ends, whatever way it ends.
pub(crate) struct Running(&'static Gate);

impl Drop for Running {
    fn drop(&mut self) {
        let mut running = self.0.count();
        *running -= 1;
        if *running == 0 {
            self.0.ended.notify_all();
        }
    }
}

static SAVES: Gate = Gate::new();

/// A write that the close has to wait for: the settings writer's (RFC-093 §4.6) holds the gate of a save. Taken on the
/// window's thread, before the job starts, and dropped when it ends.
pub(crate) fn enter_job() -> Running {
    SAVES.enter()
}

/// Blocks until every save that is running has ended, for at most `limit`; `true` when none is. The close handler's
/// (RFC-093 §4.5): after it the file is whole, old or new, and the job's temporary file is gone.
pub(crate) fn wait_for_saves(limit: Duration) -> bool {
    SAVES.wait(limit)
}

// ── asking for a save ────────────────────────────────────────────────────────

/// Save (`force_new_path = false`) or Save As (`true`).
pub(crate) fn handle_save(ctx: AppCtx, force_new_path: bool) {
    start_save(ctx, Mode::Save { force_new_path }, None);
}

/// "Overwrite" in the changed-on-disk dialog: the same job without the check, which is the question it answers.
pub(crate) fn handle_overwrite(ctx: AppCtx) {
    start_save(ctx, Mode::Overwrite, None);
}

/// "Save" in an unsaved-changes dialog that was asked by `pending` (Open, New, Open recent): the dialog is hidden while the
/// save runs, and `pending` goes on from the continuation, or comes back (RFC-093 §4.3).
/// `true`: the job started (and `pending` is in its hands).
pub(crate) fn handle_save_then(ctx: AppCtx, pending: Modal) -> bool {
    start_save(
        ctx,
        Mode::Save {
            force_new_path: false,
        },
        Some(pending),
    )
}

#[derive(Debug, Clone, Copy)]
enum Mode {
    Save { force_new_path: bool },
    Overwrite,
}

/// Does what [`handle_save`] says, or remembers it for after the job in flight. `true`: a job started.
fn start_save(mut ctx: AppCtx, mode: Mode, then: Option<Modal>) -> bool {
    if ctx.saving.peek().in_flight {
        // Remembered, not dropped and not run at once (§4.3). A repeat adds nothing; a Save As is a different request
        // from a Save and replaces it (§5 decision 1), while a Save behind a waiting Save As adds nothing: the Save As
        // saves the text.
        if let Mode::Save { force_new_path } = mode {
            let mut saving = ctx.saving.write();
            let as_new = saving.follow_up.unwrap_or(false) || force_new_path;
            saving.follow_up = Some(as_new);
        }
        return false;
    }
    let force_new_path = matches!(
        mode,
        Mode::Save {
            force_new_path: true
        }
    );
    // RFC-088: a save never writes a draft that is older than the text area. On a disagreement the value is read
    // back, and this save goes on by itself when it has it (this function is asked again).
    if matches!(mode, Mode::Save { .. })
        && !crate::shell::actions::draft_sync_gate(ctx, force_new_path)
    {
        return false;
    }
    if !commit_pending(ctx) {
        return false;
    }
    let existing = if force_new_path {
        None
    } else {
        ctx.session.read().file_path().map(Path::to_path_buf)
    };
    let path = match existing.clone() {
        Some(path) => path,
        // A native modal dialog: on the window's thread, before the job (§4.1).
        None => match file_dialog::choose_save_path(&ctx.dialog_labels()) {
            Ok(path) => path,
            Err(outcome) => {
                let written = Written::of(&ctx.session.read());
                if let Some(key) = apply_save_outcome(&mut ctx.session.write(), outcome, &written) {
                    ctx.status.set(key.into());
                }
                return false;
            }
        },
    };
    // The file must still be what the document was made from (RFC-068 §7.6), checked in the job, next to the write:
    // unless this is Overwrite, or a path just chosen.
    let check = match (mode, existing) {
        (Mode::Save { .. }, Some(_)) => Some(ctx.session.read().disk_stamp()),
        _ => None,
    };
    let written = Written::of(&ctx.session.read());
    let job = SaveJob {
        path,
        text: written.text.clone(),
        profile: ctx.session.read().profile().clone(),
        check,
    };
    launch(ctx, job, written, then);
    true
}

/// Starts the job and returns at once.
fn launch(mut ctx: AppCtx, job: SaveJob, written: Written, then: Option<Modal>) {
    let hides_a_dialog = then.is_some();
    {
        let mut saving = ctx.saving.write();
        saving.in_flight = true;
        saving.then = then;
    }
    if hides_a_dialog {
        ctx.modal.set(Modal::None);
    }
    let write = ctx.saving.peek().write;
    let running = SAVES.enter();
    spawn(async move {
        let mut handle = tokio::task::spawn_blocking(move || {
            let _running = running;
            job.run(&write)
        });
        let joined = match tokio::time::timeout(SAYING_AFTER, &mut handle).await {
            Ok(joined) => joined,
            Err(_) => {
                // Still running after 250 ms: the line says so, unless something else has ended it.
                if ctx.saving.peek().in_flight {
                    ctx.status.set("status.saving".into());
                }
                handle.await
            }
        };
        // A job that panicked is a save that failed, said in the words of any other.
        let result = joined.unwrap_or(JobResult::Outcome(SaveOutcome::Failed {
            kind: io::ErrorKind::Other,
        }));
        finish_job(ctx, &written, result);
    });
}

// ── the continuation ─────────────────────────────────────────────────────────

/// What a finished job does to the session and the screen: on the window's thread (§4.1).
pub(crate) fn finish_job(mut ctx: AppCtx, written: &Written, result: JobResult) {
    let (mut then, mut follow_up) = {
        let mut saving = ctx.saving.write();
        saving.in_flight = false;
        (saving.then.take(), saving.follow_up.take())
    };
    let mut saved = false;
    match result {
        JobResult::Changed => {
            // The question comes first; what waited on this save does not run over it.
            ctx.modal.set(Modal::ExternalModified);
            then = None;
            follow_up = None;
        }
        JobResult::Outcome(outcome) => {
            saved = matches!(outcome, SaveOutcome::Saved { .. });
            if let Some(key) = apply_save_outcome(&mut ctx.session.write(), outcome, written) {
                ctx.status.set(key.into());
            }
        }
    }
    // A save asked for during the job runs now, with the text as it is now, through the whole path; only after a save
    // that happened (a failure drops it: a save after a failure is the user's choice).
    if saved
        && let Some(force_new_path) = follow_up
        && start_save(ctx, Mode::Save { force_new_path }, then.clone())
    {
        return; // what waits goes on from that job's end
    }
    if let Some(pending) = then {
        if saved && !has_unsaved(ctx) {
            go_on(ctx, pending);
        } else {
            // The save did not happen, or text was typed while it ran: the question comes back, with the status line
            // saying why.
            ctx.modal.set(pending);
        }
    }
    run_deferred(ctx);
}

/// What an unsaved-changes dialog goes on to, once nothing is unsaved (or the user discarded it).
pub(crate) fn go_on(mut ctx: AppCtx, pending: Modal) {
    ctx.modal.set(Modal::None);
    match pending {
        Modal::UnsavedBeforeOpen => {
            handle_load(file_dialog::open_markdown(&ctx.dialog_labels()), ctx)
        }
        Modal::UnsavedBeforeNew => handle_new(ctx),
        Modal::UnsavedBeforeOpenRecent { path } => {
            handle_load(file_dialog::open_markdown_path(Path::new(&path)), ctx);
        }
        _ => {}
    }
}

// ── what waits for a job ─────────────────────────────────────────────────────

/// `true` when a job is running: `what` is remembered, and the caller stops. It runs when the job ends, as it would have
/// (the last one asked for is the one that runs) (RFC-093 §4.3).
pub(crate) fn defer_while_saving(mut ctx: AppCtx, what: Deferred) -> bool {
    if !ctx.saving.peek().in_flight {
        return false;
    }
    ctx.saving.write().deferred = Some(what);
    true
}

fn run_deferred(mut ctx: AppCtx) {
    if ctx.saving.peek().in_flight {
        return;
    }
    let Some(what) = ctx.saving.write().deferred.take() else {
        return;
    };
    match what {
        Deferred::Open => handle_open_guarded(ctx),
        Deferred::New => handle_new_guarded(ctx),
        Deferred::OpenRecent(path) => open_recent_path(ctx, path),
        Deferred::Reload => handle_reload(ctx),
    }
}

#[cfg(test)]
mod tests;
