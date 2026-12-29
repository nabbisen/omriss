//! The Open recent list's side of the shell (RFC-083 §15 item 6): opening and closing it, what it shows,
//! and what choosing a file does.
//!
//! A file is chosen **through the ordinary Open**: unsaved changes are asked about first, with the same
//! dialog Open asks them with, and the file is read by the same function, so a file that is gone, or cannot
//! be read, gives the ordinary open failure.

use dioxus::prelude::*;
use omriss_components::{OpenRecentEvent, RecentList};

use crate::file::file_dialog;
use crate::shell::actions::handle_load;
use crate::shell::app_ctx::{AppCtx, Modal, change_settings, has_unsaved};
use crate::shell::save_flow::{Deferred, defer_while_saving};
use crate::shell::settings_dialog::open_settings;
use crate::storage::settings::SettingChange;

/// Opens the list.
pub(crate) fn open_recent(mut ctx: AppCtx) {
    ctx.modal.set(Modal::OpenRecent);
}

/// Closes it, if it is what is open.
pub(crate) fn close_recent(mut ctx: AppCtx) {
    if matches!(*ctx.modal.peek(), Modal::OpenRecent) {
        ctx.modal.set(Modal::None);
    }
}

/// What the list shows now: the files that exist, newest first; or why there are none.
pub(crate) fn recent_list(ctx: AppCtx) -> RecentList {
    let store = ctx.settings.read();
    let settings = store.settings();
    RecentList::of(settings.remember_recent, settings.valid_recent_files())
}

/// Opens `path` the way Open does: after the question about unsaved changes, if there are any.
pub(crate) fn open_recent_path(mut ctx: AppCtx, path: String) {
    if defer_while_saving(ctx, Deferred::OpenRecent(path.clone())) {
        return;
    }
    if has_unsaved(ctx) {
        ctx.modal.set(Modal::UnsavedBeforeOpenRecent { path });
    } else {
        ctx.modal.set(Modal::None);
        handle_load(
            file_dialog::open_markdown_path(std::path::Path::new(&path)),
            ctx,
        );
    }
}

/// Does what the user chose in the list.
pub(crate) fn handle_open_recent_event(event: OpenRecentEvent, ctx: AppCtx) {
    match event {
        OpenRecentEvent::Open(path) => open_recent_path(ctx, path),
        // Where to turn remembering on: Settings, with Recent files open, so that its switch is there.
        OpenRecentEvent::Settings => {
            change_settings(
                ctx,
                SettingChange::Disclosure {
                    name: omriss_components::Disclosure::RecentFiles
                        .name()
                        .to_string(),
                    open: true,
                },
            );
            open_settings(ctx);
        }
    }
}

#[cfg(test)]
mod tests;
