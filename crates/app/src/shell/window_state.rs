//! The window's size and maximized state, remembered (RFC-083 §15 item 7; GitHub #10).
//!
//! * At start the window opens at the size last kept, maximized if it was, and is then **held to the
//!   monitor it opened on**, so a smaller monitor never gets a window larger than itself.
//! * The size is written when the window is closed, and **after a resize settles** (not on every step of a
//!   drag), so a crash does not lose it. While the window is maximized only that is written: the size it
//!   comes back to is kept.
//! * The window's position is **not** kept (§3): it breaks when a monitor is disconnected.
//!
//! Nothing is written for a window that is as it was started: a user who never resizes it has no new
//! settings file for it.

use std::cell::Cell;
use std::rc::Rc;

use dioxus::desktop::tao::dpi::LogicalSize;
use dioxus::desktop::tao::event::{Event, WindowEvent};
use dioxus::desktop::{use_wry_event_handler, window};
use dioxus::prelude::*;

use crate::shell::app_ctx::{AppCtx, change_settings};
use crate::storage::settings::{AppSettings, SettingChange, WindowSize};

/// The size the window opens at when none was kept.
pub(crate) const DEFAULT_SIZE: WindowSize = WindowSize {
    width: 1080,
    height: 720,
};

/// Waits until a resize has been still for 800 ms. A script that is a constant: none is built from data.
const SETTLE_SCRIPT: &str = "await new Promise((r) => setTimeout(r, 800)); return 0;";

/// The size the window is asked for at start, and whether it starts maximized.
pub(crate) fn start_window(settings: &AppSettings) -> (WindowSize, bool) {
    (
        settings.window_size.unwrap_or(DEFAULT_SIZE),
        settings.window_maximized,
    )
}

/// What to write for a window of `size`, `maximized`, given `kept` (what the settings hold now) and
/// `started` (what the window was asked to start as): nothing, when it is as it was.
pub(crate) fn changes_for(
    settings: &AppSettings,
    started: WindowSize,
    size: Option<WindowSize>,
    maximized: bool,
) -> Vec<SettingChange> {
    let mut changes = Vec::new();
    if maximized != settings.window_maximized {
        changes.push(SettingChange::WindowMaximized(maximized));
    }
    // While maximized the size of the window is the screen's, not the one it comes back to.
    if let (false, Some(size)) = (maximized, size) {
        let kept = settings.window_size.unwrap_or(started);
        if size != kept {
            changes.push(SettingChange::WindowSize(size));
        }
    }
    changes
}

/// The window as it is now: its size in logical pixels (None while minimized or too small to be real) and
/// whether it is maximized.
fn current() -> (Option<WindowSize>, bool) {
    let w = window();
    let maximized = w.is_maximized();
    if w.is_minimized() {
        return (None, maximized);
    }
    let logical: LogicalSize<f64> = w.inner_size().to_logical(w.scale_factor());
    let size = (logical.width >= 1.0 && logical.height >= 1.0).then(|| WindowSize {
        width: logical.width.round() as u32,
        height: logical.height.round() as u32,
    });
    (size.map(|s| s.limited_to(None)), maximized)
}

fn save(ctx: AppCtx, started: WindowSize) {
    let (size, maximized) = current();
    let changes = changes_for(ctx.settings.read().settings(), started, size, maximized);
    for change in changes {
        change_settings(ctx, change);
    }
}

/// Holds the window to the monitor it is on, at start. A window that is maximized is the monitor's already.
fn hold_to_monitor(started: WindowSize, maximized: bool) {
    if maximized {
        return;
    }
    let w = window();
    let Some(monitor) = w.current_monitor() else {
        return;
    };
    let physical = monitor.size();
    let logical: LogicalSize<f64> = physical.to_logical(monitor.scale_factor());
    let monitor_size = WindowSize {
        width: logical.width.floor() as u32,
        height: logical.height.floor() as u32,
    };
    let held = started.limited_to(Some(monitor_size));
    if held != started {
        w.set_inner_size(LogicalSize::new(
            f64::from(held.width),
            f64::from(held.height),
        ));
    }
}

/// Remembers the window. Called once, from `App`.
pub(crate) fn use_window_state(ctx: AppCtx, started: WindowSize, maximized_at_start: bool) {
    // A page that is not in a window (the tests render `App` on its own) has no window to remember. The
    // answer never changes for a page, so the hooks below are always or never called.
    if try_consume_context::<std::rc::Rc<dioxus::desktop::DesktopService>>().is_none() {
        return;
    }
    use_hook(move || hold_to_monitor(started, maximized_at_start));
    let generation = use_hook(|| Rc::new(Cell::new(0u64)));
    use_wry_event_handler(move |event, _| {
        let Event::WindowEvent { event, .. } = event else {
            return;
        };
        match event {
            WindowEvent::Resized(_) => {
                let now = generation.get() + 1;
                generation.set(now);
                let generation = generation.clone();
                spawn(async move {
                    // Still: nothing resized it again while this waited.
                    let _ = document::eval(SETTLE_SCRIPT).await;
                    if generation.get() == now {
                        save(ctx, started);
                    }
                });
            }
            // The last chance: the window is still there to be asked.
            WindowEvent::CloseRequested => save(ctx, started),
            _ => {}
        }
    });
}

#[cfg(test)]
mod tests;
