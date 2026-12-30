//! RFC-080 §15.1 item 3, Level 2: the Document Map in a narrow window is a panel, and the shell's rules for it.
//!
//! What is held here: the panel starts closed whatever was saved; it opens and closes by the one toggle (F9, Quick Actions) and by
//! "Go to Document Map"; **none of it is written to the settings**; and where the keyboard goes when it closes follows why it closed.

use dioxus::prelude::*;
use omriss_components::{AreaRequest, AreaWanted, PanelClose};
use omriss_ui::Command;

use super::with_ctx;
use crate::shell::app_ctx::{AppCtx, MapPanel};
use crate::shell::dispatch::{close_map_panel, dispatch};

fn narrow(ctx: AppCtx) {
    let mut n = ctx.narrow;
    n.set(true);
}

/// The `data-focus-go` a request for `wanted` would carry, after what has been asked so far.
fn asking(ctx: AppCtx, wanted: AreaWanted) -> Option<String> {
    ctx.area_request.peek().asking(wanted).attribute()
}

#[test]
fn the_map_in_a_narrow_window_starts_closed_whatever_was_saved() {
    with_ctx(|ctx| {
        assert!(*ctx.map_visible.peek(), "saved as shown");
        assert!(ctx.map_shown(), "a wide window shows it");
        narrow(ctx);
        assert!(
            !ctx.map_shown(),
            "a narrow one does not: the panel is closed"
        );
        assert_eq!(*ctx.map_panel.peek(), MapPanel::Closed);
    });
}

#[test]
fn the_toggle_opens_and_closes_the_panel_and_never_touches_the_saved_choice() {
    with_ctx(|ctx| {
        narrow(ctx);
        let saved = ctx.settings.peek().settings().document_map_visible;
        dispatch(Command::ToggleDocumentMap, ctx);
        assert_eq!(*ctx.map_panel.peek(), MapPanel::OpenByKey);
        assert!(ctx.map_shown());
        dispatch(Command::ToggleDocumentMap, ctx);
        assert_eq!(*ctx.map_panel.peek(), MapPanel::Closed);
        assert!(!ctx.map_shown());
        // The saved choice, in the signal and in the settings the writer holds, is where it was.
        assert!(*ctx.map_visible.peek());
        assert_eq!(ctx.settings.peek().settings().document_map_visible, saved);
    });
}

#[test]
fn a_saved_hidden_map_is_still_hidden_when_the_window_widens_after_a_panel() {
    with_ctx(|ctx| {
        let mut visible = ctx.map_visible;
        visible.set(false);
        narrow(ctx);
        dispatch(Command::ToggleDocumentMap, ctx);
        assert!(ctx.map_shown(), "the panel is open");
        assert!(!*ctx.map_visible.peek(), "and the choice is as it was");
        let mut n = ctx.narrow;
        n.set(false);
        assert!(
            !ctx.map_shown(),
            "a window that is wide again shows the saved choice"
        );
    });
}

#[test]
fn go_to_the_map_opens_the_panel_and_asks_for_the_map() {
    with_ctx(|ctx| {
        narrow(ctx);
        let wanted = asking(ctx, AreaWanted::Map);
        dispatch(Command::GoToMap, ctx);
        assert_eq!(*ctx.map_panel.peek(), MapPanel::OpenByKey);
        assert_eq!(ctx.area_request.peek().attribute(), wanted);
        // With the panel open, "Go to" shows nothing again and hides nothing.
        dispatch(Command::GoToMap, ctx);
        assert_eq!(*ctx.map_panel.peek(), MapPanel::OpenByKey);
    });
}

#[test]
fn in_a_wide_window_nothing_of_the_panel_is_used() {
    with_ctx(|ctx| {
        dispatch(Command::ToggleDocumentMap, ctx);
        assert!(!*ctx.map_visible.peek(), "hidden, as it was");
        assert_eq!(*ctx.map_panel.peek(), MapPanel::Closed);
        dispatch(Command::GoToMap, ctx);
        assert!(*ctx.map_visible.peek());
        assert_eq!(*ctx.map_panel.peek(), MapPanel::Closed);
    });
}

#[test]
fn closing_gives_the_keyboard_back_to_where_the_panel_was_opened_from() {
    // Opened from the strip, closed by Close, F9 or Esc: the strip takes it back.
    with_ctx(|ctx| {
        narrow(ctx);
        let mut panel = ctx.map_panel;
        panel.set(MapPanel::OpenFromStrip);
        let before = ctx.area_request.peek().attribute();
        close_map_panel(ctx, PanelClose::Dismissed);
        assert_eq!(*ctx.map_panel.peek(), MapPanel::Closed);
        assert_eq!(*ctx.strip_take.peek(), 1);
        assert_eq!(
            ctx.area_request.peek().attribute(),
            before,
            "the Writing Area is not asked"
        );
    });
    // Opened by a key: the Writing Area.
    with_ctx(|ctx| {
        narrow(ctx);
        let mut panel = ctx.map_panel;
        panel.set(MapPanel::OpenByKey);
        let wanted = asking(ctx, AreaWanted::Writing);
        close_map_panel(ctx, PanelClose::Dismissed);
        assert_eq!(ctx.area_request.peek().attribute(), wanted);
        assert_eq!(*ctx.strip_take.peek(), 0);
    });
}

#[test]
fn opening_a_section_from_the_panel_closes_it_and_the_keyboard_goes_to_the_writing_area() {
    for from in [MapPanel::OpenFromStrip, MapPanel::OpenByKey] {
        with_ctx(|ctx| {
            narrow(ctx);
            let mut panel = ctx.map_panel;
            panel.set(from);
            let wanted = asking(ctx, AreaWanted::Writing);
            close_map_panel(ctx, PanelClose::SectionOpened);
            assert_eq!(*ctx.map_panel.peek(), MapPanel::Closed, "{from:?}");
            assert_eq!(ctx.area_request.peek().attribute(), wanted, "{from:?}");
            assert_eq!(*ctx.strip_take.peek(), 0, "{from:?}");
        });
    }
}

#[test]
fn a_click_outside_closes_it_and_moves_the_keyboard_nowhere() {
    with_ctx(|ctx| {
        narrow(ctx);
        let mut panel = ctx.map_panel;
        panel.set(MapPanel::OpenFromStrip);
        let before = ctx.area_request.peek().attribute();
        close_map_panel(ctx, PanelClose::ClickedOutside);
        assert_eq!(*ctx.map_panel.peek(), MapPanel::Closed);
        assert_eq!(ctx.area_request.peek().attribute(), before);
        assert_eq!(*ctx.strip_take.peek(), 0);
    });
}

#[test]
fn closing_a_panel_that_is_not_open_does_nothing() {
    with_ctx(|ctx| {
        narrow(ctx);
        let before = ctx.area_request.peek().attribute();
        for why in [
            PanelClose::Dismissed,
            PanelClose::SectionOpened,
            PanelClose::ClickedOutside,
        ] {
            close_map_panel(ctx, why);
        }
        assert_eq!(ctx.area_request.peek().attribute(), before);
        assert_eq!(*ctx.strip_take.peek(), 0);
        let _ = AreaRequest::default();
    });
}
