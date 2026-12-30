//! 0.18.0 D.2: whatever replaces the document closes the search panel.
//!
//! New and Reload are run. Open and a recent file go through `handle_load`, which writes
//! the user's settings file, so that one is checked by what it calls.

use std::cell::Cell;

use dioxus::dioxus_core::NoOpMutations;
use dioxus::prelude::*;
use omriss_components::{SectionTitleAction, SectionTitleChoice};
use omriss_ui::EditorSession;
use omriss_ui::i18n::{Locale, t};

use super::{handle_new, handle_reload, handle_section_title_choice};
use crate::shell::app_ctx::{AppCtx, Modal};

thread_local! {
    static CTX: Cell<Option<AppCtx>> = const { Cell::new(None) };
}

fn host() -> Element {
    let ctx = AppCtx {
        session: use_signal(EditorSession::new_document),
        draft: use_signal(String::new),
        status: use_signal(String::new),
        selected_card: use_signal(|| 0),
        modal: use_signal(Modal::default),
        recent_files: use_signal(Vec::new),
        locale: use_signal(|| Locale::En),
        language_choice: use_signal(|| omriss_components::LanguageChoice::Computer),
        map_visible: use_signal(|| true),
        narrow: use_signal(|| false),
        map_panel: use_signal(crate::shell::app_ctx::MapPanel::default),
        strip_take: use_signal(|| 0),
        search_open: use_signal(|| true),
        search_epoch: use_signal(|| 0),
        palette_open: use_signal(|| false),
        palette_start: use_signal(omriss_components::PaletteStart::default),
        area_request: use_signal(omriss_components::AreaRequest::default),
        preview_open: use_signal(|| false),
        settings: use_signal(Default::default),
        notices: use_signal(Vec::new),
        wrap: use_signal(|| true),
        text_size: use_signal(omriss_ui::TextSize::default),
        colors: use_signal(omriss_ui::Colors::default),
        writing_font: use_signal(omriss_ui::WritingFont::default),
        line_spacing: use_signal(omriss_ui::LineSpacing::default),
        system_palette: use_signal(|| omriss_ui::Palette::Dark),
        settings_undo: use_signal(|| None),
        saving: use_signal(Default::default),
    };
    CTX.with(|c| c.set(Some(ctx)));
    rsx! {}
}

/// Runs `action` with the panel open, and says whether it still is.
fn open_after(action: impl FnOnce(AppCtx)) -> bool {
    let mut dom = VirtualDom::new(host);
    dom.rebuild_in_place();
    dom.render_immediate(&mut NoOpMutations);
    let ctx = CTX.with(Cell::get).expect("mounted");
    dom.in_scope(ScopeId::ROOT, || {
        assert!(*ctx.search_open.peek());
        action(ctx);
        *ctx.search_open.peek()
    })
}

#[test]
fn a_new_document_closes_the_search_panel() {
    assert!(!open_after(handle_new));
}

#[test]
fn reload_from_disk_closes_the_search_panel() {
    let path = std::env::temp_dir().join(format!("omriss-d2-{}.md", std::process::id()));
    std::fs::write(&path, "# One\n\nfrom disk\n").unwrap();
    let open = open_after(|mut ctx| {
        ctx.session
            .set(EditorSession::open("# One\n".to_string(), Some(path.clone())).unwrap());
        handle_reload(ctx);
        assert!(ctx.session.peek().source().contains("from disk"));
    });
    std::fs::remove_file(&path).unwrap();
    assert!(!open);
}

/// Each way the document is replaced says so, and there is one way to say it.
#[test]
fn every_replacement_of_the_document_goes_through_one_function() {
    let code = omriss_source_text::without_test_modules(include_str!("../actions.rs"));
    for name in ["handle_load", "handle_new", "handle_reload"] {
        let start = code
            .find(&format!("fn {name}("))
            .unwrap_or_else(|| panic!("{name}"));
        let body = &code[start..start + code[start..].find("\n}\n").expect("its end")];
        assert!(body.contains("document_replaced(ctx);"), "{name}");
    }
    assert_eq!(code.matches("input_ledger::forget()").count(), 1);
}

// ── 0.18.0 E.2: an add that would not produce its section ───────────────────

/// Each add command, from the title dialog, in a document ending inside an unclosed code
/// fence: nothing changes, and the status says why, in words each language has.
#[test]
fn an_add_inside_an_unclosed_block_changes_nothing_and_says_why() {
    const SOURCE: &str = "# One\n\n```\nunclosed\n";
    for action in [
        SectionTitleAction::AddTopLevel,
        SectionTitleAction::AddInside,
        SectionTitleAction::AddAfter,
    ] {
        open_after(|mut ctx| {
            ctx.session
                .set(EditorSession::open(SOURCE.to_string(), None).unwrap());
            let first = ctx.session.peek().outline_items()[0].id;
            ctx.session.write().focus(first).unwrap();
            handle_section_title_choice(action, SectionTitleChoice::Confirm("New".into()), ctx);
            assert_eq!(ctx.session.peek().source(), SOURCE, "{action:?}");
            assert!(!ctx.session.peek().can_undo(), "{action:?}");
            assert_eq!(
                *ctx.status.peek(),
                "error.struct.inside_block",
                "{action:?}"
            );
        });
    }
    for locale in Locale::ALL {
        let words = t(*locale, "error.struct.inside_block");
        assert_ne!(words, "error.struct.inside_block", "{locale:?}");
    }
}
