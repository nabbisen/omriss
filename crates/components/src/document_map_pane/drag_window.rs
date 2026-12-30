//! The page's part of a drag in the Document Map (RFC-092 §11 D2–D4): one script, started with the Map, that tells the
//! application when a drag is over without a drop, and scrolls the Map while the pointer is near its edge.
//!
//! It is not a field's answer (RFC-090): the page tells the application one thing, `cancel`, and the application tells
//! the page whether a drag is on, with two scripts of one line each.

use dioxus::prelude::*;

use super::map_drop::{Drag, cancel};

/// The application says a drag is on.
const ON: &str = "if (window.__omrissMapDrag) window.__omrissMapDrag.set(true);";
/// The application says no drag is on.
const OFF: &str = "if (window.__omrissMapDrag) window.__omrissMapDrag.set(false);";

/// The page script of a drag (D2–D4), installed once: while a drag is on (Rust says so with `set`), a release outside
/// the Map, Esc and a button that is no longer held cancel it, and the Map scrolls when the pointer is near its top or
/// bottom edge. Each says `cancel`, once, to the Rust side, which ends the drag. A new install ends the old one.
const DRAG_SCRIPT: &str = r#"
const old = window.__omrissMapDrag;
if (old && old.dispose) old.dispose();
const st = { on: false, y: 0, raf: 0 };
const tree = () => document.querySelector('.document-map-tree');
// A press in the Map must not start a selection: dragged into the Writing Area it would select text there, and the
// page then swallows the next Esc of the next drag, so that drag cannot be cancelled (RFC-092 §12.4).
let pressed = false;
const onDown = (e) => { const t = tree(); pressed = e.button === 0 && !!t && t.contains(e.target); };
const onSelect = (e) => { if (pressed) e.preventDefault(); };
const cancel = () => { if (st.on) { st.on = false; dioxus.send('cancel'); } };
const onMove = (e) => { if (e.buttons === 0) pressed = false; st.y = e.clientY; if (st.on && e.buttons === 0) cancel(); };
const onUp = (e) => { pressed = false; if (!st.on) return; const t = tree(); if (!t || !t.contains(e.target)) cancel(); };
const onKey = (e) => {
  if (st.on && e.key === 'Escape') { e.preventDefault(); e.stopPropagation(); cancel(); }
};
const EDGE = 36, FASTEST = 18;
const tick = () => {
  if (st.on) {
    const t = tree();
    if (t) {
      const r = t.getBoundingClientRect();
      let d = 0;
      if (st.y < r.top + EDGE) d = -Math.ceil(FASTEST * Math.min(1, (r.top + EDGE - st.y) / EDGE));
      else if (st.y > r.bottom - EDGE) d = Math.ceil(FASTEST * Math.min(1, (st.y - (r.bottom - EDGE)) / EDGE));
      if (d) t.scrollTop += d;
    }
  }
  st.raf = requestAnimationFrame(tick);
};
window.addEventListener('mousedown', onDown, true);
document.addEventListener('selectstart', onSelect, true);
window.addEventListener('mousemove', onMove, true);
window.addEventListener('mouseup', onUp, true);
window.addEventListener('keydown', onKey, true);
st.raf = requestAnimationFrame(tick);
let finish;
const done = new Promise((resolve) => { finish = resolve; });
window.__omrissMapDrag = {
  set(on) { st.on = on; },
  dispose() {
    window.removeEventListener('mousedown', onDown, true);
    document.removeEventListener('selectstart', onSelect, true);
    window.removeEventListener('mousemove', onMove, true);
    window.removeEventListener('mouseup', onUp, true);
    window.removeEventListener('keydown', onKey, true);
    cancelAnimationFrame(st.raf);
    finish();
  },
};
await done;
"#;

/// Installs the page script, and tells it whether a drag is on. Called once by the Map, above its early return.
pub(super) fn use_drag_window(drag: Signal<Option<Drag>>, status: Signal<String>) {
    #[cfg(test)]
    super::map_drop::MOUNTED.with(|m| m.set(Some(drag)));
    use_hook(move || {
        spawn(async move {
            let mut script = document::eval(DRAG_SCRIPT);
            while let Ok(message) = script.recv::<String>().await {
                if message == "cancel" {
                    cancel(drag, status);
                }
            }
        });
    });
    use_effect(move || {
        let _ = if drag.read().is_some() {
            document::eval(ON)
        } else {
            document::eval(OFF)
        };
    });
}
