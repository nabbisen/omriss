//! RFC-083 §15 item 7: the window's size and maximized state are kept, held to the monitor, and never
//! written for a window that is as it was started. The real window is the GUI and Windows checks'.

use super::{DEFAULT_SIZE, changes_for, start_window};
use crate::storage::settings::{AppSettings, SettingChange, WindowSize};

fn size(width: u32, height: u32) -> WindowSize {
    WindowSize { width, height }
}

#[test]
fn a_window_with_nothing_kept_opens_at_the_default_size_not_maximized() {
    assert_eq!(start_window(&AppSettings::default()), (DEFAULT_SIZE, false));
}

#[test]
fn what_was_kept_is_what_it_opens_at() {
    let kept = AppSettings {
        window_size: Some(size(900, 600)),
        window_maximized: true,
        ..AppSettings::default()
    };
    assert_eq!(start_window(&kept), (size(900, 600), true));
}

#[test]
fn a_window_as_it_was_started_writes_nothing() {
    let none = AppSettings::default();
    assert!(changes_for(&none, DEFAULT_SIZE, Some(DEFAULT_SIZE), false).is_empty());
    let kept = AppSettings {
        window_size: Some(size(900, 600)),
        ..AppSettings::default()
    };
    assert!(changes_for(&kept, size(900, 600), Some(size(900, 600)), false).is_empty());
}

#[test]
fn a_resized_window_writes_its_size_and_nothing_else() {
    let none = AppSettings::default();
    assert_eq!(
        changes_for(&none, DEFAULT_SIZE, Some(size(1000, 700)), false),
        vec![SettingChange::WindowSize(size(1000, 700))]
    );
}

#[test]
fn a_maximized_window_writes_only_that_and_keeps_the_size_it_comes_back_to() {
    let kept = AppSettings {
        window_size: Some(size(900, 600)),
        ..AppSettings::default()
    };
    assert_eq!(
        changes_for(&kept, size(900, 600), Some(size(1920, 1080)), true),
        vec![SettingChange::WindowMaximized(true)],
        "the screen's size is not the window's"
    );
    // Already kept as maximized: nothing to write.
    let maximized = AppSettings {
        window_maximized: true,
        ..kept
    };
    assert!(changes_for(&maximized, size(900, 600), Some(size(1920, 1080)), true).is_empty());
}

#[test]
fn leaving_maximized_writes_that_and_the_size_it_came_back_to() {
    let kept = AppSettings {
        window_size: Some(size(900, 600)),
        window_maximized: true,
        ..AppSettings::default()
    };
    assert_eq!(
        changes_for(&kept, size(900, 600), Some(size(1000, 650)), false),
        vec![
            SettingChange::WindowMaximized(false),
            SettingChange::WindowSize(size(1000, 650)),
        ]
    );
}

#[test]
fn a_minimized_window_has_no_size_to_write() {
    let kept = AppSettings::default();
    assert!(changes_for(&kept, DEFAULT_SIZE, None, false).is_empty());
}

#[test]
fn a_size_is_held_to_the_monitor_and_never_below_the_smallest_window() {
    let monitor = Some(size(1366, 768));
    assert_eq!(size(1920, 1080).limited_to(monitor), size(1366, 768));
    assert_eq!(size(1000, 1000).limited_to(monitor), size(1000, 768));
    assert_eq!(size(1000, 700).limited_to(monitor), size(1000, 700));
    // A monitor smaller than the smallest window does not make the window unusable.
    assert_eq!(
        size(1000, 700).limited_to(Some(size(500, 400))),
        WindowSize::SMALLEST
    );
    assert_eq!(size(10, 10).limited_to(None), WindowSize::SMALLEST);
}
