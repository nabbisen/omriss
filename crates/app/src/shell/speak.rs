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

use omriss_components::Spoken;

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
    // AtkLive: ATK_LIVE_POLITE = 1, ATK_LIVE_ASSERTIVE = 2 (the enum is stable ABI; the crate's own type needs a feature this does not need).
    let live: i32 = if spoken.assertive { 2 } else { 1 };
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
