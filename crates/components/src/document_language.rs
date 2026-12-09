//! RFC-079 §3.1: the page says which language it is in, and which way it is written.
//!
//! Without `lang` on `<html>` a screen reader reads the Japanese interface with an English voice, and
//! the engine may pick a Chinese font for the kanji. Both attributes are set on the root element when
//! the window opens, and again whenever the language is changed.

use dioxus::prelude::*;
use omriss_ui::i18n::Locale;

/// A constant: the two values are data, and reach the script through the eval channel.
const LANGUAGE_SCRIPT: &str = "const [lang, dir] = await dioxus.recv(); \
    document.documentElement.lang = lang; document.documentElement.dir = dir;";

/// Keeps `<html lang dir>` the interface's.
#[component]
pub fn DocumentLanguage(locale: Signal<Locale>) -> Element {
    use_effect(move || {
        let locale = *locale.read();
        let eval = document::eval(LANGUAGE_SCRIPT);
        let _ = eval.send([locale.tag(), locale.direction()]);
    });
    rsx! {}
}

#[cfg(test)]
mod tests;
