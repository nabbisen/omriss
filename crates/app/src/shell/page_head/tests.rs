use super::*;

#[test]
fn the_head_turns_dns_prefetching_off_and_keeps_what_it_had() {
    let head = page_head(omriss_ui::TextSize::NORMAL, omriss_ui::Colors::Computer);
    assert!(head.contains(r#"<meta http-equiv="x-dns-prefetch-control" content="off">"#));
    assert!(head.contains(omriss_components::STARTUP_HEAD));
    assert!(head.contains(omriss_components::NO_ENGINE_HISTORY_HEAD));
}

/// The tag is a head element, not a script: it needs no `eval`, and it is read as the page is parsed.
#[test]
fn the_tag_is_one_meta_element_with_no_script() {
    assert!(NO_DNS_PREFETCH_HEAD.starts_with("<meta "));
    assert!(NO_DNS_PREFETCH_HEAD.ends_with('>'));
    assert!(!NO_DNS_PREFETCH_HEAD.contains("<script"));
    assert_eq!(NO_DNS_PREFETCH_HEAD.matches('<').count(), 1);
}

/// The window is given this head and no other: `main.rs` asks for [`page_head`], so a head built
/// there by hand cannot leave the tag out.
#[test]
fn the_window_is_given_the_head_from_this_module() {
    let main = omriss_source_text::without_test_modules(include_str!("../../main.rs"));
    assert!(
        main.contains(".with_custom_head(shell::page_head::page_head(")
            && main.contains("settings.settings().text_size,")
            && main.contains("settings.settings().colors,"),
        "the window opens at the size and the colors that were kept"
    );
    assert!(
        !main.contains("NO_ENGINE_HISTORY_HEAD"),
        "the pieces are joined in page_head.rs"
    );
    assert_eq!(main.matches("with_custom_head(").count(), 1);
}

/// RFC-080 §11.1.2: the window opens at the text size it was left at, from the head.
#[test]
fn the_head_gives_each_size_the_window_opens_at() {
    for size in omriss_ui::TextSize::OFFERED {
        let head = page_head(size, omriss_ui::Colors::Computer);
        assert!(
            head.contains(&format!("font-size: {}%", size.percent())),
            "{head}"
        );
    }
}

/// The head names the colors the window opens in, one way for each choice (RFC-080 §11.1.4).
#[test]
fn the_head_gives_each_choice_of_colors_the_window_opens_in() {
    for colors in omriss_ui::Colors::ALL {
        let head = page_head(omriss_ui::TextSize::NORMAL, colors);
        assert!(
            head.contains(&omriss_components::colors_head(colors)),
            "{colors:?}: {head}"
        );
        assert!(head.contains(&format!("\"{}\"", colors.attr())), "{head}");
    }
}
