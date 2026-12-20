//! RFC-064 §9f.2: the "loaded" sentence takes focus after the press of "Load remote images", and
//! at no other time it is drawn. The focus script claims on every insertion of an element that
//! carries `data-focus-claim`, so the attribute is what is tested: present for the render that
//! follows the press, absent for every other.

use dioxus::dioxus_core::NoOpMutations;
use dioxus::prelude::*;
use omriss_ui::EditorSession;
use omriss_ui::i18n::Locale;

use crate::PreviewPane;
use crate::test_keys::{click_without_rendering, settle};
use crate::test_texts::{Rendered, elements_in};

const SOURCE: &str = "# One\n![a diagram](https://example.com/d.png)\n";

thread_local! {
    static LOADED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

fn host() -> Element {
    let session = use_signal(|| {
        let mut s = EditorSession::open(SOURCE.into(), None).unwrap();
        let one = s.outline_items()[0].id;
        s.focus(one).unwrap();
        if LOADED.with(|l| l.get()) {
            s.load_remote_images();
        }
        s
    });
    rsx! {
        PreviewPane { session, locale: use_signal(Locale::default), on_close: |_| {} }
    }
}

fn mounted(already_loaded: bool) -> VirtualDom {
    LOADED.with(|l| l.set(already_loaded));
    let mut dom = VirtualDom::new(host);
    dom.rebuild_in_place();
    settle(&mut dom);
    dom
}

fn claims(dom: &VirtualDom) -> Vec<Rendered> {
    elements_in(dom)
        .into_iter()
        .filter(|e| e.attr("data-focus-claim").is_some())
        .collect()
}

fn load_button(dom: &VirtualDom) -> dioxus::dioxus_core::ElementId {
    elements_in(dom)
        .into_iter()
        .find(|e| e.attr("class") == Some("preview-remote-load"))
        .and_then(|e| e.id)
        .expect("the Load remote images button")
}

#[test]
fn the_sentence_claims_focus_for_the_render_after_the_press_and_not_after() {
    let mut dom = mounted(false);
    assert!(claims(&dom).is_empty(), "the notice: nothing to claim yet");
    let button = load_button(&dom);
    click_without_rendering(&mut dom, button);
    dom.render_immediate(&mut NoOpMutations);
    let asked = claims(&dom);
    assert_eq!(asked.len(), 1, "the sentence asks, once: {asked:?}");
    assert_eq!(asked[0].tag, "div");
    settle(&mut dom);
    assert!(
        claims(&dom).is_empty(),
        "the claim ended with that showing, so a later render does not take focus again"
    );
    // The sentence itself is still there, and still the one the claim would target.
    let all = elements_in(&dom);
    assert!(
        all.iter()
            .any(|e| e.attr("data-focus-claim-target").is_some()),
        "the loaded sentence is drawn"
    );
}

#[test]
fn a_preview_opened_with_the_images_already_loaded_does_not_take_focus() {
    // Back to the source and Preview again, or another section of a document whose images were
    // asked for: the sentence is drawn, and focus stays on the Back button (`autofocus`).
    let dom = mounted(true);
    assert!(
        elements_in(&dom)
            .iter()
            .any(|e| e.attr("data-focus-claim-target").is_some()),
        "the loaded sentence is drawn"
    );
    assert!(claims(&dom).is_empty(), "and it asks for nothing");
}

/// A sentence that takes focus shows that it has it (RFC-064 §9f.2): no rule takes the ring away.
#[test]
fn the_focused_sentence_shows_its_focus() {
    let css = include_str!("../../../app/assets/style.css").replace("\r\n", "\n");
    let rules: Vec<&str> = css
        .lines()
        .filter(|l| l.contains(".preview-remote-notice") && l.contains(":focus"))
        .collect();
    assert!(!rules.is_empty(), "the sentence has a rule for its focus");
    for rule in rules {
        assert!(!rule.contains("outline: none"), "{rule}");
        assert!(rule.contains("outline: 2px solid"), "{rule}");
    }
}

thread_local! {
    static SETUP: std::cell::Cell<(bool, Locale, bool)> = const { std::cell::Cell::new((false, Locale::En, false)) };
}

fn setup_host() -> Element {
    let (no_network, locale, images) = SETUP.with(std::cell::Cell::get);
    if no_network {
        use_context_provider(|| crate::NoNetwork);
    }
    let session = use_signal(move || {
        let source = if images {
            SOURCE.to_string()
        } else {
            "# One\n![a diagram](https://example.com/d.png)\n![b](https://example.com/e.png)\n"
                .to_string()
        };
        let mut s = EditorSession::open(source, None).unwrap();
        let one = s.outline_items()[0].id;
        s.focus(one).unwrap();
        s
    });
    rsx! {
        PreviewPane { session, locale: use_signal(move || locale), on_close: |_| {} }
    }
}

fn shown(no_network: bool, locale: Locale, one_image: bool) -> (Vec<Rendered>, Vec<String>) {
    SETUP.with(|s| s.set((no_network, locale, one_image)));
    (
        crate::test_texts::elements_of_settled(setup_host),
        crate::test_texts::texts_of_settled(setup_host),
    )
}

/// RFC-074 §8.3: with no network the preview does not offer what would wait for nothing. It says, in words and in
/// both languages, that this version cannot load images from the internet, with how many are not shown.
#[test]
fn without_a_network_the_preview_offers_no_button_and_says_why() {
    for (locale, one, many) in [
        (
            Locale::En,
            "This version of omriss cannot load images from the internet, so the 1 remote image in this preview is not shown.",
            "This version of omriss cannot load images from the internet, so the 2 remote images in this preview are not shown.",
        ),
        (
            Locale::Ja,
            "このバージョンの omriss は、インターネット上の画像を読み込めません。このプレビューにあるリモート画像 1 枚は表示されません。",
            "このバージョンの omriss は、インターネット上の画像を読み込めません。このプレビューにあるリモート画像 2 枚は表示されません。",
        ),
    ] {
        for (images_one, want) in [(true, one), (false, many)] {
            let (elements, texts) = shown(true, locale, images_one);
            assert!(
                !elements
                    .iter()
                    .any(|e| e.attr("class") == Some("preview-remote-load")),
                "{locale:?}: no button that waits for nothing"
            );
            assert!(texts.iter().any(|t| t == want), "{locale:?}: {texts:?}");
        }
    }
}

#[test]
fn with_a_network_the_preview_still_offers_to_load_and_says_nothing_of_the_missing_network() {
    for locale in [Locale::En, Locale::Ja] {
        let (elements, texts) = shown(false, locale, true);
        assert!(
            elements
                .iter()
                .any(|e| e.attr("class") == Some("preview-remote-load")),
            "{locale:?}"
        );
        assert!(
            !texts
                .iter()
                .any(|t| t.contains("インターネット上の画像") || t.contains("from the internet")),
            "{locale:?}: {texts:?}"
        );
    }
}
