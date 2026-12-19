//! RFC-080 §5.3, §11.1.4: the page says which colors it is in, and the application learns which palette
//! the computer asks for.
//!
//! * **At the start** the choice is in the page's head ([`colors_head`]), as the page is parsed: a window
//!   that is chosen Dark never shows Light first.
//! * **When it is changed** [`DocumentColors`] sets `data-colors` on the root element. The style sheet
//!   does the rest (it holds the palettes, `contrast_tests.rs` holds them to their tiers).
//! * **"The same as my computer"** is `data-colors="computer"`: the style sheet follows
//!   `prefers-color-scheme` and `prefers-contrast: more` itself, live. The page also *tells* the
//!   application which palette that is now ([`WATCH_SCRIPT`]), so that the dialog can say "currently: Dark".

use dioxus::prelude::*;
use omriss_ui::{Colors, Palette};

/// A constant: the name is data, and reaches the script through the eval channel.
const COLORS_SCRIPT: &str = "document.documentElement.dataset.colors = await dioxus.recv();";

/// Says the palette the computer asks for, now and whenever it changes. The same two questions the style
/// sheet asks, in the same way (`light` is true for "no preference", as in the style sheet).
const WATCH_SCRIPT: &str = "const light = matchMedia('(prefers-color-scheme: light)'); \
    const more = matchMedia('(prefers-contrast: more)'); \
    const say = () => dioxus.send((light.matches ? 'light' : 'dark') + (more.matches ? '-high' : '')); \
    say(); \
    light.addEventListener('change', say); \
    more.addEventListener('change', say);";

/// The `<head>` part that names the colors as the page is parsed. A script that sets one attribute.
/// Built only from a [`Colors`], which is one of five names.
pub fn colors_head(colors: Colors) -> String {
    format!(
        "<script>document.documentElement.dataset.colors = \"{}\";</script>",
        colors.attr()
    )
}

/// Keeps `<html data-colors>` the one chosen, and `system` the palette the computer asks for.
#[component]
pub fn DocumentColors(colors: Signal<Colors>, system: Signal<Palette>) -> Element {
    use_effect(move || {
        let name = colors.read().attr();
        let eval = document::eval(COLORS_SCRIPT);
        let _ = eval.send(name);
    });
    use_hook(move || {
        spawn(async move {
            let mut watch = document::eval(WATCH_SCRIPT);
            let mut system = system;
            while let Ok(name) = watch.recv::<String>().await {
                if let Some(palette) = Palette::from_attr(&name) {
                    if *system.peek() != palette {
                        system.set(palette);
                    }
                }
            }
        })
    });
    rsx! {}
}

#[cfg(test)]
mod tests;
