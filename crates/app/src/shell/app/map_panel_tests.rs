//! RFC-080 §15.1 item 3, level 2: what the shell does with the panel's state that is not a command: the body's classes (a panel never
//! squeezes the Writing Area, so the body is the same with it open as closed) and a panel that is closed when the window changes.

use dioxus::dioxus_core::NoOpMutations;
use dioxus::prelude::*;

use super::{body_class, use_panel_for_this_window};
use crate::shell::app_ctx::MapPanel;

/// In a narrow window the body says `map-hidden narrow` whether the panel is open or not (the strip is where the Map was, so the Writing
/// Area has the same place and the same column either way); `map-panel` says only that the panel is over it. In a wide one the saved choice.
#[test]
fn the_body_of_a_narrow_window_is_the_same_with_the_panel_open_or_closed() {
    for visible in [true, false] {
        for open in [MapPanel::OpenFromStrip, MapPanel::OpenByKey] {
            assert_eq!(
                body_class(true, open, visible),
                "body map-hidden narrow map-panel"
            );
        }
        assert_eq!(
            body_class(true, MapPanel::Closed, visible),
            "body map-hidden narrow"
        );
    }
    // The classes of the open panel are the closed ones and one more: the Writing Area's rules are the ones of `map-hidden narrow`.
    let shut = body_class(true, MapPanel::Closed, true);
    let open = body_class(true, MapPanel::OpenByKey, true);
    assert!(open.starts_with(shut));
    // A wide window: the saved choice is the whole of it, and the panel is not a thing there.
    assert_eq!(body_class(false, MapPanel::Closed, true), "body");
    assert_eq!(
        body_class(false, MapPanel::Closed, false),
        "body map-hidden"
    );
    assert_eq!(body_class(false, MapPanel::OpenByKey, true), "body");
    assert!(!body_class(false, MapPanel::OpenByKey, false).contains("narrow"));
}

thread_local! {
    static SIGNALS: std::cell::Cell<Option<(Signal<bool>, Signal<MapPanel>)>> = const { std::cell::Cell::new(None) };
}

fn host() -> Element {
    let narrow = use_signal(|| true);
    let map_panel = use_signal(|| MapPanel::Closed);
    use_panel_for_this_window(narrow, map_panel);
    SIGNALS.with(|s| s.set(Some((narrow, map_panel))));
    rsx! {}
}

fn settle(dom: &mut VirtualDom) {
    for _ in 0..4 {
        dom.render_immediate(&mut NoOpMutations);
    }
}

/// An open panel is closed when the window becomes wide, and when it becomes narrow again; it is not closed by anything else.
#[test]
fn an_open_panel_is_closed_when_the_window_changes_and_only_then() {
    let mut dom = VirtualDom::new(host);
    dom.rebuild_in_place();
    settle(&mut dom);
    let (mut narrow, mut panel) = SIGNALS.with(|s| s.get()).expect("mounted");
    dom.in_scope(ScopeId::ROOT, || panel.set(MapPanel::OpenFromStrip));
    settle(&mut dom);
    assert!(
        dom.in_scope(ScopeId::ROOT, || panel.peek().is_open()),
        "the window did not change: the panel stays"
    );
    for to in [false, true] {
        dom.in_scope(ScopeId::ROOT, || panel.set(MapPanel::OpenByKey));
        settle(&mut dom);
        dom.in_scope(ScopeId::ROOT, || narrow.set(to));
        settle(&mut dom);
        assert!(
            !dom.in_scope(ScopeId::ROOT, || panel.peek().is_open()),
            "the window became narrow: {to}"
        );
    }
}
