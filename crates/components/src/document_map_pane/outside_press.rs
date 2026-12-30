//! A press of the pointer anywhere but the panel and its strip, while the Document Map is a panel on the screen (RFC-080 §15.1 item 3): the
//! page says so, once per press, and the application judges it: a panel is closed by it only while no drag is on (a drag starts inside the
//! panel; a release is not a press). One watch, started with the Map, as the drag's is (`drag_window.rs`).

use dioxus::prelude::*;

use super::map_drop::Drag;
use crate::document_narrow::PanelClose;

/// Constant, as every script is. Only a panel on the screen is told of (a column has no panel to close), and a press inside the panel or on the
/// strip is not "outside".
const OUTSIDE_SCRIPT: &str = "document.addEventListener('pointerdown', (e) => { \
    if (!document.querySelector('.document-map-pane.as-panel')) return; \
    if (e.target && e.target.closest && e.target.closest('.document-map-pane, .map-strip')) return; \
    dioxus.send('outside'); \
}, true);";

/// Starts the watch. The shell closes a panel that is open and does nothing for one that is not.
pub(super) fn use_outside_press(
    drag: Signal<Option<Drag>>,
    on_close_panel: EventHandler<PanelClose>,
) {
    use_hook(move || {
        spawn(async move {
            let mut script = document::eval(OUTSIDE_SCRIPT);
            while script.recv::<String>().await.is_ok() {
                if drag.peek().is_none() {
                    on_close_panel.call(PanelClose::ClickedOutside);
                }
            }
        });
    });
}
