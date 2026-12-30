//! RFC-080 §15.1 item 3: the page says whether the window is **narrow**, and the application learns it.
//!
//! Narrow is narrower than `omriss_ui::NARROW_BELOW_REM` `rem` (44.25): the Document Map (16.25) and the Writing Area's least width (28). In a
//! narrow window the Map is a panel over the Writing Area, which it never squeezes (§5.6).
//!
//! * **The page measures it**, as [`NARROW_SCRIPT`]. The width is asked in `rem` because an element that is `44.25rem` wide is as wide as
//!   the root's font size makes it: a change of the text size resizes it, and a resize observer on it says so, with the window's own
//!   `resize` for the other half. So "width ÷ the root's font size, on resize and on a text-size change" is one comparison with no division
//!   and no parsing of a font size. It tells the application only when the answer changes.
//! * **The application sets `narrow`** on the body from what it is told. A window starts as not narrow until the page's first answer (a
//!   few milliseconds), which is also what the layout check's static page has; the check says its window's answer through
//!   [`NarrowAtStart`], by the rule `omriss_ui::is_narrow`, which is the rule the script applies.

use dioxus::prelude::*;

/// A constant, as every script is (`eval_path_tests`). The `44.25` in it is `omriss_ui::NARROW_BELOW_REM`; the test holds the two the same.
pub const NARROW_SCRIPT: &str = "const limit = 44.25; \
    const probe = document.createElement('div'); \
    probe.setAttribute('aria-hidden', 'true'); \
    probe.style.cssText = 'position:fixed;top:0;left:0;height:0;overflow:hidden;visibility:hidden;pointer-events:none;width:' + limit + 'rem'; \
    document.body.appendChild(probe); \
    let last = null; \
    const say = () => { \
        const narrow = document.documentElement.clientWidth < probe.getBoundingClientRect().width; \
        if (narrow !== last) { last = narrow; dioxus.send(narrow); } \
    }; \
    new ResizeObserver(say).observe(probe); \
    window.addEventListener('resize', say); \
    say();";

/// What the layout check, whose page runs no script, says in the page's place: the answer the script would give for the window it draws.
/// Read once, as the application starts. A window that is really open has none, and starts as not narrow.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NarrowAtStart(pub bool);

/// The Document Map in a narrow window is a **panel** over the Writing Area, closed until it is asked for (§15.1 item 3). Never written to
/// the settings: the saved choice is for a wide window, and applies again when the window widens.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MapPanel {
    #[default]
    Closed,
    /// Opened by the strip: closing it puts the keyboard back on the strip.
    OpenFromStrip,
    /// Opened by a key or a command (F9, "Go to Document Map"): closing it puts the keyboard in the Writing Area.
    OpenByKey,
}

impl MapPanel {
    pub fn is_open(self) -> bool {
        self != MapPanel::Closed
    }
}

/// Why the panel closes, which decides where the keyboard goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PanelClose {
    /// Its Close, F9 or Esc: the keyboard goes back to where the panel was opened from.
    Dismissed,
    /// A section was opened from it (a row's click or Enter): the keyboard goes to the Writing Area, where the section is.
    SectionOpened,
    /// A click outside it: the click puts the keyboard where it was made.
    ClickedOutside,
}

/// Keeps `narrow` what the page last said.
#[component]
pub fn DocumentNarrow(narrow: Signal<bool>) -> Element {
    use_hook(move || {
        spawn(async move {
            let mut watch = document::eval(NARROW_SCRIPT);
            let mut narrow = narrow;
            while let Ok(answer) = watch.recv::<bool>().await {
                if *narrow.peek() != answer {
                    narrow.set(answer);
                }
            }
        })
    });
    rsx! {}
}

#[cfg(test)]
mod tests;
