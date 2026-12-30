//! RFC-083 §15 item 7: the window's size and maximized state are kept, held to the monitor, and never
//! written for a window that is as it was started. The real window is the GUI and Windows checks'.

use super::{DEFAULT_SIZE, Now, changes_for, narrow_at_start, start_window};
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

fn shown(width: u32, height: u32, maximized: bool) -> Now {
    Now::Shown {
        size: Some(size(width, height)),
        maximized,
    }
}

/// A monitor larger than any window these tests use.
const BIG: Option<WindowSize> = Some(WindowSize {
    width: 3840,
    height: 2160,
});

#[test]
fn a_window_as_it_was_started_writes_nothing() {
    let none = AppSettings::default();
    assert!(
        changes_for(
            &none,
            BIG,
            shown(DEFAULT_SIZE.width, DEFAULT_SIZE.height, false)
        )
        .is_empty()
    );
    let kept = AppSettings {
        window_size: Some(size(900, 600)),
        ..AppSettings::default()
    };
    assert!(changes_for(&kept, BIG, shown(900, 600, false)).is_empty());
}

#[test]
fn a_resized_window_writes_its_size_and_nothing_else() {
    let none = AppSettings::default();
    assert_eq!(
        changes_for(&none, BIG, shown(1000, 700, false)),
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
        changes_for(&kept, BIG, shown(1920, 1080, true)),
        vec![SettingChange::WindowMaximized(true)],
        "the screen's size is not the window's"
    );
    // Already kept as maximized: nothing to write.
    let maximized = AppSettings {
        window_maximized: true,
        ..kept
    };
    assert!(changes_for(&maximized, BIG, shown(1920, 1080, true)).is_empty());
}

#[test]
fn leaving_maximized_writes_that_and_the_size_it_came_back_to() {
    let kept = AppSettings {
        window_size: Some(size(900, 600)),
        window_maximized: true,
        ..AppSettings::default()
    };
    assert_eq!(
        changes_for(&kept, BIG, shown(1000, 650, false)),
        vec![
            SettingChange::WindowMaximized(false),
            SettingChange::WindowSize(size(1000, 650)),
        ]
    );
}

#[test]
fn a_minimized_window_writes_nothing_whatever_it_reports() {
    // Windows reports a minimized window as 0 by 0 or at an off-screen size, and may still say it is
    // maximized (RFC-083 §16 item 5): none of it is the user's choice.
    for kept in [
        AppSettings::default(),
        AppSettings {
            window_size: Some(size(900, 600)),
            window_maximized: true,
            ..AppSettings::default()
        },
    ] {
        assert!(changes_for(&kept, BIG, Now::Minimized).is_empty());
    }
}

/// §16 items 3 and 4: the monitor is smaller than the kept size, the window opens held to it, and that
/// is not a resize: nothing is written, and the kept size is not replaced.
#[test]
fn a_window_held_to_the_monitor_writes_nothing_and_keeps_the_size_that_was_kept() {
    let monitor = Some(size(1366, 768));
    let kept = AppSettings {
        window_size: Some(size(1920, 1080)),
        ..AppSettings::default()
    };
    // The window is as it was asked to be: the kept size, held.
    assert!(changes_for(&kept, monitor, shown(1366, 768, false)).is_empty());
    // The same, when the kept size is only wider than the monitor.
    let wide = AppSettings {
        window_size: Some(size(1600, 700)),
        ..AppSettings::default()
    };
    assert!(changes_for(&wide, monitor, shown(1366, 700, false)).is_empty());
    // Maximized at the start, held too: nothing is written for it either, and nothing about its size.
    let maximized = AppSettings {
        window_size: Some(size(1920, 1080)),
        window_maximized: true,
        ..AppSettings::default()
    };
    assert!(changes_for(&maximized, monitor, shown(1366, 768, true)).is_empty());
    // The user's own resize is written, and it is then the kept size.
    assert_eq!(
        changes_for(&kept, monitor, shown(1200, 700, false)),
        vec![SettingChange::WindowSize(size(1200, 700))]
    );
    // A kept size below the monitor's is not held, and a window that left it is a resize.
    let small = AppSettings {
        window_size: Some(size(900, 600)),
        ..AppSettings::default()
    };
    assert_eq!(
        changes_for(&small, monitor, shown(1366, 768, false)),
        vec![SettingChange::WindowSize(size(1366, 768))]
    );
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

// ── the first frame is the rule's answer (RFC-080 §15.8 item 3) ─────────────

/// The rule, applied by hand to a width and a text size: 44.25 rem is 708 px at 100 %, 885 at 125 % and 1062 at 150 %
/// (the sizes that are offered; 175 and 200 % are PR 4's).
fn the_rule(width: u32, percent: i64) -> bool {
    let narrow_below = 44.25 * 16.0 * percent as f64 / 100.0;
    f64::from(width) < narrow_below
}

fn at(width: u32, percent: i64, maximized: bool) -> AppSettings {
    AppSettings {
        window_size: Some(size(width, 600)),
        window_maximized: maximized,
        text_size: omriss_ui::TextSize::from_percent(percent).unwrap(),
        ..AppSettings::default()
    }
}

/// The start state is the rule's answer for the size the window is asked for and the text size, at every size, size of text and
/// side of the edge: one pixel either way of it.
#[test]
fn the_start_state_is_the_rules_answer_for_the_saved_size_and_text_size() {
    for percent in [100, 125, 150] {
        let edge = (44.25 * 16.0 * percent as f64 / 100.0).round() as u32;
        for width in [500, edge - 1, edge, edge + 1, 1080, 1920, 3840] {
            assert_eq!(
                narrow_at_start(&at(width, percent, false), BIG),
                the_rule(width, percent),
                "{width} px at {percent} %"
            );
        }
    }
    // Nothing kept: the default window, by the rule.
    for percent in [100, 125, 150] {
        let settings = AppSettings {
            text_size: omriss_ui::TextSize::from_percent(percent).unwrap(),
            ..AppSettings::default()
        };
        assert_eq!(
            narrow_at_start(&settings, BIG),
            the_rule(DEFAULT_SIZE.width, percent),
            "the default window at {percent} %"
        );
    }
}

/// A window is held to the monitor it opens on, and a maximized one is as wide as the monitor: that is the width the page will have.
#[test]
fn the_start_state_is_for_the_window_as_it_is_held_to_the_monitor() {
    let small = Some(size(640, 480));
    // 1600 kept, a monitor of 640: the window is 640 wide, which is narrow at 100 %.
    assert!(narrow_at_start(&at(1600, 100, false), small));
    assert!(!narrow_at_start(&at(1600, 100, false), BIG));
    // Maximized: the monitor's width, whatever the size that is kept for un-maximizing.
    assert!(narrow_at_start(&at(1600, 100, true), small));
    assert!(!narrow_at_start(&at(300, 100, true), BIG));
    assert!(narrow_at_start(&at(1600, 150, true), Some(size(1000, 700))));
    // The monitor is not known and the window is maximized: the shell cannot tell, and it is not narrow (the page answers).
    assert!(!narrow_at_start(&at(300, 100, true), None));
    // A window that is not maximized has its own size, with or without a monitor.
    assert!(narrow_at_start(&at(600, 100, false), None));
}
