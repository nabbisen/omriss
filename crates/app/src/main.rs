//! Desktop entry point: detects the startup locale, loads settings, configures
//! the window, and launches the root component (RFC-001, RFC-010, RFC-035,
//! RFC-036).

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod cli;
mod file;
mod input;
mod locale;
mod shell;
mod storage;

use dioxus::desktop::{Config, WindowBuilder};
use omriss_ui::PRODUCT_NAME;

use crate::locale::{detect_locale, startup_locale};
use crate::shell::settings_notice::StartupNotices;
use crate::storage::settings::SettingsStore;

fn main() {
    // RFC-083 §10: the settings are loaded here, once. What could not be read is told to the
    // user by the shell (`StartupNotices`), never swallowed; and everything after this changes
    // the one copy the shell holds.
    let (settings, notices) = SettingsStore::load();
    let locale = startup_locale(settings.settings(), detect_locale());
    // RFC-063: the first argument (excluding the program name) is the file
    // to open at startup, if any.
    let startup_arg = cli::interpret(std::env::args_os().skip(1));

    let window = WindowBuilder::new()
        .with_title(PRODUCT_NAME)
        .with_inner_size(dioxus::desktop::LogicalSize::new(1080.0, 720.0));
    // RFC-064 §4.3's CSP is deliberately not wired here: as specified it
    // blocks the framework's UI events (`connect-src`) and `document::eval`
    // (`script-src` without `'unsafe-eval'`). See `shell::csp` for the
    // evidence and what wiring it would take.
    dioxus::LaunchBuilder::desktop()
        .with_cfg(
            Config::new()
                .with_window(window)
                .with_menu(None)
                // The page is named before any effect runs (RFC-060 §11 item 2), and the
                // engine's own undo is off from the first keystroke (0.18.0 D.1).
                .with_custom_head(format!(
                    "{}{}",
                    omriss_components::STARTUP_HEAD,
                    omriss_components::NO_ENGINE_HISTORY_HEAD
                )),
        )
        .with_context(locale)
        .with_context(settings)
        .with_context(StartupNotices(notices))
        .with_context(startup_arg)
        .launch(shell::app::App);
}
