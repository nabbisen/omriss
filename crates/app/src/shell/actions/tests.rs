//! 0.18.0 D.2: whatever replaces the document closes the search panel.
//!
//! New and Reload are run. Open and a recent file go through `handle_load`, which writes
//! the user's settings file, so that one is checked by what it calls.

use std::cell::Cell;

use dioxus::dioxus_core::NoOpMutations;
use dioxus::prelude::*;
use omriss_ui::EditorSession;
use omriss_ui::i18n::Locale;

use super::{handle_new, handle_reload};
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
        map_visible: use_signal(|| true),
        search_open: use_signal(|| true),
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
    let code = include_str!("../actions.rs").replace("\r\n", "\n");
    for name in ["handle_load", "handle_new", "handle_reload"] {
        let start = code
            .find(&format!("fn {name}("))
            .unwrap_or_else(|| panic!("{name}"));
        let body = &code[start..start + code[start..].find("\n}\n").expect("its end")];
        assert!(body.contains("document_replaced(ctx);"), "{name}");
    }
    assert_eq!(code.matches("input_ledger::forget()").count(), 1);
}
