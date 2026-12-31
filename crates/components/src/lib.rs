//! Dioxus components for Omriss, built on `omriss-ui`'s renderer-independent
//! view state (RFC-075).
//!
//! This crate holds everything that draws, and nothing that touches the
//! platform: no file system, no dialogs, no settings, no windowing. Those
//! belong to the host application (`omriss`). That split is what lets a second
//! host be written without untangling this crate.

pub mod draft_sync;
mod field;
mod focus;
pub mod input_ledger;

#[cfg(test)]
mod command_palette_tests;
#[cfg(test)]
mod commit_path_tests;
#[cfg(test)]
mod composition_guard_tests;
#[cfg(test)]
mod contrast_tests;
#[cfg(test)]
mod dialog_rule_tests;
#[cfg(test)]
mod draft_set_tests;
#[cfg(test)]
mod eval_path_tests;
#[cfg(test)]
mod field_rule_tests;
#[cfg(test)]
mod focus_path_tests;
#[cfg(test)]
mod gate_path_tests;
#[cfg(test)]
mod history_keys_tests;
#[cfg(test)]
mod landmark_tests;
#[cfg(test)]
mod map_hidden_why_tests;
#[cfg(test)]
mod map_keys_tests;
#[cfg(test)]
mod map_panel_tests;
#[cfg(test)]
mod map_toggle_tests;
#[cfg(test)]
mod overview_keys_tests;
#[cfg(test)]
mod saved_rule_tests;
#[cfg(test)]
mod settle_tests;
#[cfg(test)]
mod size_limits_tests;
#[cfg(test)]
mod source_scan;
#[cfg(test)]
mod test_keys;
#[cfg(test)]
mod test_texts;
#[cfg(test)]
mod text_area_sites_tests;
#[cfg(test)]
mod title_path_tests;
#[cfg(test)]
mod toolbar_tests;
#[cfg(test)]
mod user_text_source_tests;

mod breadcrumb;
mod chord;
mod command_palette;
mod confirm_delete_dialog;
mod document_colors;
mod document_language;
pub(crate) mod document_map_pane;
mod document_narrow;
mod document_text_size;
mod document_title;
mod document_writing;
mod error_dialog;
mod ext_modified_dialog;
mod field_name;
mod focused_content_pane;
mod history_keys;
mod icon;
mod messages;
mod navigation;
mod notice_banner;
mod open_recent_dialog;
mod overview_keys;
mod overview_pane;
mod preview_pane;
mod raw_source;
mod root_keys;
mod search_panel;
mod sentence;
mod settings_dialog;
mod shortcut_attr;
mod split_dialog;
mod status_bar;
mod structure_request;
mod toolbar;
mod unreadable;
mod unsaved_dialog;
mod welcome;

pub use breadcrumb::Breadcrumb;
pub use chord::{chord, chord_of, input_method_has_the_key};
pub use command_palette::{CommandPalette, PaletteStart};
pub use confirm_delete_dialog::{ConfirmDeleteChoice, ConfirmDeleteDialog};
pub use document_colors::{DocumentColors, colors_head};
pub use document_language::DocumentLanguage;
pub use document_map_pane::DocumentMapPane;
pub use document_narrow::{DocumentNarrow, MapPanel, NARROW_SCRIPT, NarrowAtStart, PanelClose};
pub use document_text_size::{DocumentTextSize, TEXT_SIZE_SCRIPT, text_size_head};
pub use document_title::{DocumentTitle, STARTUP_HEAD};
pub use document_writing::{DocumentWriting, WRITING_SCRIPT, writing_head};
pub use error_dialog::ErrorDialog;
pub use ext_modified_dialog::{ExtModifiedChoice, ExtModifiedDialog};
pub use field::{CREATED_SCRIPT, Caret, use_field_script};
pub use focus::{
    AreaRequest, AreaWanted, FOCUS_SCRIPT, PartFocusLog, use_focus_in, use_focus_script,
};
pub use focused_content_pane::FocusedContentPane;
pub use history_keys::{
    DocumentSurfaces, HistoryKey, NO_ENGINE_HISTORY_HEAD, act_on_history, history_key,
    is_history_key,
};
pub use messages::{MessageProvider, MessageRegion, Spoken};
pub use navigation::{Direction, go};
pub use notice_banner::NoticeLine;
pub use open_recent_dialog::{OpenRecentDialog, OpenRecentEvent, RecentList};
pub use overview_keys::{OverviewKey, act_on_overview, overview_key};
pub use overview_pane::OverviewPane;
pub use preview_pane::{NoNetwork, PreviewPane};
pub use raw_source::RawSourceView;
pub use root_keys::RootKeysEndHere;
pub use search_panel::SearchPanel;
pub use sentence::SentenceText;
pub use settings_dialog::{
    Disclosure, LanguageChoice, SettingsDialog, SettingsDone, SettingsEvent, SettingsView,
};
pub use split_dialog::{SectionTitleAction, SectionTitleChoice, SectionTitleDialog};
pub use status_bar::{StatusBar, say_pieces};
pub use structure_request::{
    StructureDialog, StructureRequest, dialog_for, use_structure_requests,
};
pub use toolbar::Toolbar;
pub use unreadable::UnreadablePane;
pub use unsaved_dialog::{UnsavedChoice, UnsavedDialog};
pub use welcome::WelcomeScreen;
