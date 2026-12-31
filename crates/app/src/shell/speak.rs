//! A message said from outside the page (RFC-080 §15.11).
//!
//! On Linux the web view (WebKitGTK) sends **no** text event for anything a page writes into a live region (measured on 2.54.6 with eleven forms,
//! RFC-080 §15.10), so Orca says none of it, and a screen-reader user was not told that a save failed. The window around the web view is the
//! application's own GTK window, and ATK has a signal for exactly this: `notification` (ATK 2.50) on an accessible object, with the text and a
//! politeness (`AtkLive`); at-spi2-atk turns it into `object:announcement`, which Orca says (measured with a real Orca, `measure-shell-announce.sh`).
//! The older `announcement` (ATK 2.46, text only) is the fallback; with neither the window says nothing here and the page's announcer is all there is.
//!
//! **Said once.** This is called from the one place that counts arrivals (`MessageProvider`'s effect), once for each message that arrives and
//! never for a view change. It is never the focus that moves: the next Space or Enter would press a message's button.
//!
//! The page's own announcer stays (Windows and macOS say it through the engine). On Linux it is silent by the engine's limit, so the two never
//! both speak; `regress-speak.sh` counts what Orca says and would see the words twice the day the engine starts to speak the page's.

use dioxus::desktop::tao::event::{Event, WindowEvent};
use dioxus::desktop::{DesktopService, use_wry_event_handler};
use dioxus::prelude::*;
use omriss_components::Spoken;

/// Whether this window is the active one (RFC-080 §15.12), as the window itself says it (`Focused`), read once at the start.
///
/// A screen reader presents an announcement only from the active application, so `MessageProvider` tells the shell of a message when it can be
/// heard: at once if the window is active, else when it next becomes active, if the message still stands. Without a window around the page (the
/// tests render the page on its own) it is always active. The answer never changes for a page, so the hook below is always or never called.
pub(crate) fn use_window_active() -> ReadSignal<bool> {
    let in_a_window = try_consume_context::<std::rc::Rc<DesktopService>>().is_some();
    let mut active = use_signal(|| {
        try_consume_context::<std::rc::Rc<DesktopService>>()
            .is_none_or(|desktop| desktop.window.is_focused())
    });
    if in_a_window {
        use_wry_event_handler(move |event, _| {
            if let Event::WindowEvent {
                event: WindowEvent::Focused(focused),
                ..
            } = event
                && *active.peek() != *focused
            {
                active.set(*focused);
            }
        });
    }
    active.into()
}

/// AtkLive: `ATK_LIVE_POLITE` = 1, `ATK_LIVE_ASSERTIVE` = 2 (the enum is stable ABI; the crate's own type needs a feature this does not need).
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
fn live_of(assertive: bool) -> i32 {
    if assertive { 2 } else { 1 }
}

/// Say it, from the window's accessible object. Not on the thread that owns GTK: nothing is done (GTK is not used from another thread).
#[cfg(target_os = "linux")]
pub(crate) fn say(spoken: &Spoken) {
    use dioxus::desktop::tao::platform::unix::WindowExtUnix;
    use gtk::glib::{self, StaticType, prelude::ObjectExt};
    use gtk::prelude::WidgetExt;

    if !gtk::is_initialized_main_thread() {
        return;
    }
    let window = dioxus::desktop::window();
    let Some(accessible) = window.gtk_window().accessible() else {
        return;
    };
    let live = live_of(spoken.assertive);
    let ty = gtk::atk::Object::static_type();
    // `emit_by_name` panics on a signal the type does not have (an ATK before 2.50 has no `notification`): ask first.
    if glib::subclass::SignalId::lookup("notification", ty).is_some() {
        accessible.emit_by_name::<()>("notification", &[&spoken.words, &live]);
    } else if glib::subclass::SignalId::lookup("announcement", ty).is_some() {
        accessible.emit_by_name::<()>("announcement", &[&spoken.words]);
    }
}

#[cfg(not(target_os = "linux"))]
pub(crate) fn say(_spoken: &Spoken) {}

#[cfg(test)]
mod tests {
    /// The code of this file, without its tests.
    fn code() -> String {
        omriss_source_text::without_test_modules(include_str!("speak.rs"))
    }

    #[test]
    fn the_window_says_whether_it_is_active_and_the_page_hands_that_to_the_provider() {
        // RFC-080 §15.12: what arrives while the window is not active waits for it; so the provider is told, from the window's own events.
        let code = code();
        assert!(code.contains("WindowEvent::Focused(focused)"));
        assert!(code.contains("active.set(*focused)"));
        assert!(
            code.contains("desktop.window.is_focused()"),
            "read once at the start"
        );
        let app = omriss_source_text::without_test_modules(include_str!("app.rs"));
        assert!(app.contains("let window_active = speak::use_window_active();"));
        assert!(app.contains("active: window_active,"));
    }

    #[test]
    fn a_failure_is_assertive_and_the_structure_notice_polite_as_atk_numbers_them() {
        assert_eq!(super::live_of(true), 2, "ATK_LIVE_ASSERTIVE");
        assert_eq!(super::live_of(false), 1, "ATK_LIVE_POLITE");
    }

    #[test]
    fn the_signal_is_looked_for_before_it_is_emitted_so_an_old_atk_says_nothing_and_does_not_panic()
    {
        let code = code();
        let look = code
            .find("SignalId::lookup(\"notification\"")
            .expect("looks first");
        let emit = code
            .find("emit_by_name::<()>(\"notification\"")
            .expect("emits");
        assert!(
            look < emit,
            "emit_by_name panics on a signal the type does not have"
        );
        assert!(
            code.contains("SignalId::lookup(\"announcement\""),
            "the older signal is the fallback"
        );
        assert!(
            code.contains("is_initialized_main_thread"),
            "GTK is used only on its own thread"
        );
    }

    #[test]
    fn a_message_is_said_from_one_place_and_never_by_moving_the_focus() {
        // RFC-080 §15.11: `say` is called from the provider's handler and nowhere else (the provider is what counts arrivals), and nothing here moves
        // the focus (the next Space or Enter would press a message's button).
        let mut callers = Vec::new();
        let mut stack = vec![std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("src")];
        while let Some(dir) = stack.pop() {
            for entry in std::fs::read_dir(dir).unwrap() {
                let path = entry.unwrap().path();
                if path.is_dir() {
                    stack.push(path);
                } else if path.extension().is_some_and(|e| e == "rs") {
                    let text = std::fs::read_to_string(&path).unwrap();
                    let is_this_file = path.file_name().is_some_and(|n| n == "speak.rs");
                    if !is_this_file && text.contains("speak::say(") {
                        callers.push(path.file_name().unwrap().to_string_lossy().into_owned());
                    }
                }
            }
        }
        callers.sort();
        assert_eq!(callers, vec!["app.rs"], "{callers:?}");
        let code = code();
        assert!(
            !code.contains("grab_focus(") && !code.contains("present("),
            "saying a message never moves the focus"
        );
    }
}
