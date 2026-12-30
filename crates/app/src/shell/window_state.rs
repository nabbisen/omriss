//! The window's size and maximized state, remembered (RFC-083 §15 item 7; GitHub #10).
//!
//! * At start the window opens at the size last kept, maximized if it was, and is then **held to the
//!   monitor it opened on**, so a smaller monitor never gets a window larger than itself.
//! * The size is written when the window is closed, and **after a resize settles** (not on every step of a
//!   drag), so a crash does not lose it. While the window is maximized only that is written: the size it
//!   comes back to is kept. A minimized window writes nothing (§16 item 5).
//! * The window's position is **not** kept (§3): it breaks when a monitor is disconnected.
//!
//! Nothing is written for a window that is as it was started, **held to the monitor or not**: the kept size
//! changes only when the user resizes the window (§16 items 3 to 5).

use std::cell::Cell;
use std::rc::Rc;

use dioxus::desktop::tao::dpi::LogicalSize;
use dioxus::desktop::tao::event::{Event, WindowEvent};
use dioxus::desktop::{use_wry_event_handler, window};
use dioxus::prelude::*;

use crate::shell::app_ctx::{AppCtx, change_settings};
use crate::shell::settings_writer::change_settings_now;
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

/// Whether the window the shell asks for is **narrow** (RFC-080 §15.8 item 3): the first frame is drawn by the same rule the page
/// applies afterwards (`omriss_ui::is_narrow`), for the saved size and the text size, so a window that opens narrow never draws the
/// two panes and then collapses them (PR 1c's principle). The page stays the authority: its first answer corrects this one.
///
/// The width is the one the window is asked for, held to `monitor` as `hold_to_monitor` holds it; a maximized window is as wide as
/// the monitor. Where the monitor is not known the shell cannot tell, and the answer is today's (not narrow). What the shell cannot
/// see is Windows' own text size, which zooms the page (RFC-080 §10): there the page's answer comes within its first.
pub(crate) fn narrow_at_start(settings: &AppSettings, monitor: Option<WindowSize>) -> bool {
    let (size, maximized) = start_window(settings);
    let width = if maximized {
        monitor.map(|m| m.width)
    } else {
        Some(size.limited_to(monitor).width)
    };
    width.is_some_and(|width| omriss_ui::is_narrow(f64::from(width), settings.text_size.root_px()))
}

/// The size of the monitor the window is on, where there is a window to ask (the tests render `App` on its own).
pub(crate) fn monitor_now() -> Option<WindowSize> {
    try_consume_context::<std::rc::Rc<dioxus::desktop::DesktopService>>()?;
    monitor_size()
}

/// The window as it is now, as `changes_for` reads it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Now {
    /// Minimized: the window's size is not a size the user chose, and its maximized state may be what it
    /// was before. **Nothing is written** (RFC-083 §16 item 5).
    Minimized,
    /// Shown: its size in logical pixels (`None` while too small to be real), and whether it is maximized.
    Shown {
        size: Option<WindowSize>,
        maximized: bool,
    },
}

/// What to write for the window as it is `now`, given what the settings hold and `monitor` (the size of
/// the monitor it was opened on): **nothing, when it is as it was started.**
///
/// A window that opened held to the monitor is smaller than the size kept, and that is not a resize
/// (§16 item 4): the kept size is compared as it was held (`kept` limited to `monitor`, which is what the
/// window was asked to be), so the kept size changes only when the user resizes the window.
pub(crate) fn changes_for(
    settings: &AppSettings,
    monitor: Option<WindowSize>,
    now: Now,
) -> Vec<SettingChange> {
    let Now::Shown { size, maximized } = now else {
        return Vec::new();
    };
    let mut changes = Vec::new();
    if maximized != settings.window_maximized {
        changes.push(SettingChange::WindowMaximized(maximized));
    }
    // While maximized the size of the window is the screen's, not the one it comes back to.
    if let (false, Some(size)) = (maximized, size) {
        let as_started = settings
            .window_size
            .unwrap_or(DEFAULT_SIZE)
            .limited_to(monitor);
        if size != as_started {
            changes.push(SettingChange::WindowSize(size));
        }
    }
    changes
}

/// The window as it is now.
fn current() -> Now {
    let w = window();
    if w.is_minimized() {
        return Now::Minimized;
    }
    let maximized = w.is_maximized();
    let logical: LogicalSize<f64> = w.inner_size().to_logical(w.scale_factor());
    let size = (logical.width >= 1.0 && logical.height >= 1.0).then(|| WindowSize {
        width: logical.width.round() as u32,
        height: logical.height.round() as u32,
    });
    Now::Shown {
        size: size.map(|s| s.limited_to(None)),
        maximized,
    }
}

/// Writes what the user changed. `closing`: the window is being closed, so it is what it is.
fn save(ctx: AppCtx, monitor: Option<WindowSize>, holding: &Cell<bool>, closing: bool) {
    let now = current();
    // Still being put as it was kept (maximized again after its size was held): not a change the user made.
    if holding.replace(false)
        && !closing
        && !matches!(
            now,
            Now::Shown {
                maximized: true,
                ..
            }
        )
    {
        holding.set(true);
        return;
    }
    let changes = changes_for(ctx.settings.read().settings(), monitor, now);
    for change in changes {
        if closing {
            // The window's thread is blocked in the close handler: a write handed to a task would never run (§4.6).
            change_settings_now(ctx, change);
        } else {
            change_settings(ctx, change);
        }
    }
}

/// The size of the monitor the window is on, in logical pixels.
fn monitor_size() -> Option<WindowSize> {
    let monitor = window().current_monitor()?;
    let logical: LogicalSize<f64> = monitor.size().to_logical(monitor.scale_factor());
    Some(WindowSize {
        width: logical.width.floor() as u32,
        height: logical.height.floor() as u32,
    })
}

/// Holds the window to the monitor it is on, at start, **maximized or not** (§16 item 3): a maximized
/// window comes back, when it is un-maximized, to the size it was kept at, and that is held too. Returns
/// the monitor's size, and whether the window is being put back to maximized (so that what the window
/// reports in between is not taken for the user's).
fn hold_to_monitor(started: WindowSize, maximized: bool) -> (Option<WindowSize>, bool) {
    let monitor = monitor_size();
    let held = started.limited_to(monitor);
    if held == started {
        return (monitor, false);
    }
    let w = window();
    // Setting a size un-maximizes the window (tao does it on Windows), so it is maximized again after.
    w.set_inner_size(LogicalSize::new(
        f64::from(held.width),
        f64::from(held.height),
    ));
    if maximized {
        w.set_maximized(true);
    }
    (monitor, maximized)
}

/// Remembers the window. Called once, from `App`.
pub(crate) fn use_window_state(ctx: AppCtx, started: WindowSize, maximized_at_start: bool) {
    // A page that is not in a window (the tests render `App` on its own) has no window to remember. The
    // answer never changes for a page, so the hooks below are always or never called.
    if try_consume_context::<std::rc::Rc<dioxus::desktop::DesktopService>>().is_none() {
        return;
    }
    let (monitor, put_back) = use_hook(move || hold_to_monitor(started, maximized_at_start));
    let holding = use_hook(move || Rc::new(Cell::new(put_back)));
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
                let holding = holding.clone();
                spawn(async move {
                    // Still: nothing resized it again while this waited.
                    let _ = document::eval(SETTLE_SCRIPT).await;
                    if generation.get() == now {
                        save(ctx, monitor, &holding, false);
                    }
                });
            }
            // The last chance: the window is still there to be asked.
            WindowEvent::CloseRequested => {
                // dioxus-desktop cannot refuse a close (RFC-069), and this handler runs on the window's thread **before**
                // the window is removed and the process ends. A save that is running is waited for, so that the file is
                // whole, old or new, and the job's temporary file gone (RFC-093 §4.5). The job is on another thread and
                // needs nothing of this one to end.
                //
                // The settings writer's job holds the same gate (§4.6). What the window is, is then written here: if the wait
                // ran out (a disk that has not answered in 30 s) the file is not written a second time over the one that is
                // being written.
                if crate::shell::save_flow::wait_for_saves(crate::shell::save_flow::CLOSE_WAITS) {
                    save(ctx, monitor, &holding, true)
                }
            }
            _ => {}
        }
    });
}

#[cfg(test)]
mod tests;
