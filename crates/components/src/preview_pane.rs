//! Markdown preview pane (RFC-045): renders the focused section body as HTML
//! using the pulldown-cmark HTML renderer. Read-only — never modifies source.

use dioxus::prelude::*;
use omriss_ui::EditorSession;
use omriss_ui::i18n::{Locale, t, t_args};

/// Provided by the host when this program has **no network** (a Flatpak without `--share=network`, RFC-074 §8.3, §15.3):
/// a remote image cannot be loaded, so the preview does not offer to. Absent otherwise.
#[derive(Clone, Copy)]
pub struct NoNetwork;

#[component]
pub fn PreviewPane(
    session: Signal<EditorSession>,
    locale: Signal<Locale>,
    on_close: EventHandler<()>,
) -> Element {
    let lang = *locale.read();
    // Set by the press of "Load remote images", cleared once the sentence that replaces it has
    // taken focus (RFC-064 §9f.2): the sentence claims focus after that press, and not each time
    // the preview is opened or moved to a section with remote images, where it is merely drawn
    // again. The same flag the map's strip uses (`document_map_pane.rs`).
    let mut claim_focus = use_signal(|| false);
    let preview = session.read().preview(lang);
    let loaded = session.read().remote_images_loaded();
    let no_network = try_use_context::<NoNetwork>().is_some();
    let html = preview.html;
    let waiting = preview.remote_images;
    let title = session
        .read()
        .current_snapshot()
        .map(|s| s.title)
        .unwrap_or_default();

    // The claim ends with the showing it was made for. The effect runs after the render that
    // drew the attribute, so the focus script has seen it; the next render has none.
    use_effect(move || {
        if *claim_focus.read() && loaded {
            claim_focus.set(false);
        }
    });

    let focus_in = crate::focus::use_focus_in(omriss_ui::Part::Preview);
    rsx! {
        div {
            class: "preview-pane",
            "data-focus-scope": "panel",
            "data-focus-area": "preview",
            onfocusin: focus_in,
            role: "region",
            "aria-label": t(lang, "editor.preview"),
            div { class: "preview-header",
                h2 { class: "preview-title", lang: "", "{title}" }
                button {
                    class: "preview-back",
                    "aria-keyshortcuts": crate::shortcut_attr::keys_of(omriss_ui::Command::TogglePreview),
                    autofocus: true,
                    onclick: move |_| on_close.call(()),
                    "aria-label": t(lang, "editor.source"),
                    {t(lang, "editor.source")}
                }
            }
            // RFC-064 §9e.4: the notice appears only when the preview holds a remote image.
            // Pressing the button removes it, so the sentence that replaces it takes focus
            // (`data-focus-claim`, RFC-087 §8.5) rather than letting it fall to the page, and
            // only then (§9f.2).
            // Without a network the button would wait for nothing: the notice says, in words, that this version of omriss
            // cannot load images from the internet, and offers nothing (RFC-074 §8.3).
            if waiting > 0 && no_network {
                div { class: "preview-remote-notice", role: "status",
                    p {
                        if waiting == 1 {
                            {t(lang, "preview.remote.no_network_one")}
                        } else {
                            {t_args(lang, "preview.remote.no_network", &[("count", &waiting.to_string())])}
                        }
                    }
                }
            } else if waiting > 0 && !loaded {
                div { class: "preview-remote-notice", role: "status",
                    p {
                        if waiting == 1 {
                            {t(lang, "preview.remote.notice_one")}
                        } else {
                            {t_args(lang, "preview.remote.notice", &[("count", &waiting.to_string())])}
                        }
                    }
                    button {
                        class: "preview-remote-load",
                        onclick: move |_| {
                            claim_focus.set(true);
                            session.write().load_remote_images();
                        },
                        {t(lang, "preview.remote.load")}
                    }
                }
            }
            if waiting > 0 && loaded && !no_network {
                div {
                    class: "preview-remote-notice",
                    role: "status",
                    "data-focus-claim": if *claim_focus.read() { "true" },
                    p {
                        tabindex: "-1",
                        "data-focus-claim-target": "true",
                        {t(lang, "preview.remote.loaded")}
                    }
                }
            }
            if crate::field_name::empty_to_the_eye(&html) {
                p { class: "hint-text", {t(lang, "focus.empty_body")} }
            } else {
                div {
                    class: "preview-body",
                    // The user's text (RFC-079 §8.1).
                    lang: "",
                    // RFC-045: read-only HTML rendering; source is unchanged.
                    dangerous_inner_html: "{html}",
                }
            }
        }
    }
}

#[cfg(test)]
mod tests;
