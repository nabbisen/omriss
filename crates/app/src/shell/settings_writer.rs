//! The settings file's writes, off the window's thread (RFC-093 §4.6).
//!
//! The settings store is the durable write's second caller: every setting changed, the recent files on open, the window
//! state after a resize and on close. On a slow disk a write on the window's thread holds the window as a save did. It
//! runs here in `tokio::task::spawn_blocking`, awaited by a task `spawn`ed on the window's thread, which does what the
//! store does with the answer (`SettingsStore::finish`).
//!
//! * **One writer, in order** (§4.6). The store makes the write for what waits (`begin`) and hands back nothing more
//!   while it runs. A change made meanwhile is used at once, kept, and written by the **next** write, which the store
//!   hands back when this one ends (`finish`): every setting once, the latest value of it, in the order they were asked.
//! * **The re-read before each write stays in the writer** (§11.1): the job reads the file, applies what it carries and
//!   writes it, all off the thread.
//! * **A close waits** (§4.5): the job holds the same gate as a document save (`save_flow::enter_job`), so
//!   `wait_for_saves` covers it. The close handler then writes what the window is, **there** (`change_settings_now`): a task
//!   `spawn`ed from a handler that blocks the window's thread is never run.

use dioxus::prelude::*;

use crate::shell::app_ctx::{AppCtx, apply_update};
use crate::shell::save_flow;
use crate::storage::settings::{Begun, SettingChange, WriteJob, WriteRan};

/// Makes `change` to the settings: used at once, written off the window's thread.
pub(crate) fn change_settings(mut ctx: AppCtx, change: SettingChange) {
    let begun = ctx.settings.write().begin(change);
    if let Begun::Write(job) = begun {
        launch(ctx, job);
    }
}

/// Makes `change` and writes it **here, now**: for the close of the window, which has waited for what was running.
pub(crate) fn change_settings_now(mut ctx: AppCtx, change: SettingChange) {
    let update = ctx.settings.write().update(change);
    apply_update(&mut ctx.notices.write(), update);
}

/// Starts the write and returns at once. When it ends, the continuation starts the next one if changes were made
/// while it ran.
fn launch(ctx: AppCtx, job: WriteJob) {
    let carried = job.carried();
    let running = save_flow::enter_job();
    spawn(async move {
        let ran = tokio::task::spawn_blocking(move || {
            let _running = running;
            job.run()
        })
        .await
        // A write whose thread panicked is a write that failed, said in the words of any other.
        .unwrap_or_else(|_| WriteRan::stopped(carried));
        finish(ctx, ran);
    });
}

/// What a write did, on the window's thread: the store, the notices, and the next write.
pub(crate) fn finish(mut ctx: AppCtx, ran: WriteRan) {
    let (update, next) = ctx.settings.write().finish(ran);
    apply_update(&mut ctx.notices.write(), update);
    if let Some(next) = next {
        launch(ctx, next);
    }
}

#[cfg(test)]
mod tests;
