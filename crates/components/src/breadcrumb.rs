use dioxus::prelude::*;
use omriss_ui::i18n::{Locale, t};
use omriss_ui::{EditorSession, Spot, icon_of};

use crate::draft_sync::{open_node, open_overview};
use crate::icon::IconMark;

/// Maximum number of segments shown before collapsing the middle.
const MAX_VISIBLE: usize = 4;

#[component]
pub fn Breadcrumb(
    session: Signal<EditorSession>,
    locale: Signal<Locale>,
    draft: Signal<String>,
    status: Signal<String>,
) -> Element {
    let lang = *locale.read();
    let path = session.read().focused_path();
    if path.is_empty() {
        return rsx! {};
    }
    let total = path.len();

    let collapsed = total > MAX_VISIBLE;
    let display: Vec<(usize, bool)> = if collapsed {
        let mut v: Vec<(usize, bool)> = Vec::with_capacity(MAX_VISIBLE);
        v.push((0, false));
        v.push((usize::MAX, false));
        v.push((total - 2, false));
        v.push((total - 1, true));
        v
    } else {
        (0..total).map(|i| (i, i + 1 == total)).collect()
    };

    rsx! {
        nav {
            class: "breadcrumb",
            "aria-label": t(lang, "aria.breadcrumb"),
            // The path reads from the left, on one line, cut with an ellipsis
            // (RFC-013); the up button stays outside it, at the right edge.
            div { class: "breadcrumb-crumbs",
                for (item_idx , is_current) in display.iter() {
                    {
                        let item_idx = *item_idx;
                        let is_current = *is_current;
                        if item_idx == usize::MAX {
                            rsx! {
                                span { class: "sep", "aria-hidden": "true", " › " }
                                span { class: "ellipsis", "aria-label": t(lang, "breadcrumb.collapsed"), "…" }
                            }
                        } else {
                            let item = path[item_idx].clone();
                            let label = item.display_title(lang);
                            let label_lang = item.title_lang(lang);
                            rsx! {
                                if item_idx > 0 {
                                    span { class: "sep", "aria-hidden": "true", " › " }
                                }
                                if is_current {
                                    span {
                                        class: "here",
                                        lang: label_lang,
                                        title: "{label}",
                                        "aria-current": "page",
                                        "{label}"
                                    }
                                } else {
                                    button {
                                        class: "crumb-btn",
                                        lang: label_lang,
                                        title: "{label}",
                                        onclick: move |_| {
                                            if item.is_root {
                                                open_overview(&mut session, &mut draft, &mut status);
                                            } else {
                                                open_node(&mut session, &mut draft, &mut status, item.id);
                                            }
                                        },
                                        "{label}"
                                    }
                                }
                            }
                        }
                    }
                }
            }
            // Up one level — icon button at the right edge of the breadcrumb bar.
            button {
                class: "breadcrumb-up",
                "aria-keyshortcuts": crate::shortcut_attr::keys_of(omriss_ui::Command::UpOneLevel),
                title: t(lang, "nav.up"),
                "aria-label": t(lang, "nav.up"),
                onclick: move |_| {
                    crate::draft_sync::zoom_out(&mut session, &mut draft, &mut status);
                },
                IconMark { icon: icon_of(Spot::Command(omriss_ui::Command::UpOneLevel)) }
                {t(lang, "nav.up_short")}
            }
        }
    }
}

#[cfg(test)]
mod crumbs_tests;
#[cfg(test)]
mod tests;
