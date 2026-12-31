//! RFC-080 §15.8 item 4, by construction (read from the sources, so without Chromium): no check draws a page of its own.

/// RFC-080 §15.8 item 4, by construction: the one function that draws a page for a check is `markup_in`. `render_at`, which draws it, is
/// private to `views.rs` and called there once, by `markup_in` (every size is offered since §15.14, so there is one way); no check calls a renderer of its own, and none is left
/// that takes no window.
#[test]
fn no_check_draws_a_page_but_through_markup_in() {
    let views = include_str!("views.rs");
    assert!(views.contains("\nfn render_at("), "render_at is private");
    assert!(!views.contains("pub(super) fn render_at("));
    assert_eq!(
        views.matches("render_at(").count(),
        2,
        "its definition, and the one way markup_in draws"
    );
    assert!(
        !views.contains("pub(super) fn render("),
        "a renderer that takes no window"
    );
    for (name, source) in [
        ("mod.rs", include_str!("mod.rs")),
        ("user_text.rs", include_str!("user_text.rs")),
        ("browser.rs", include_str!("browser.rs")),
    ] {
        for forbidden in [
            ["render", "_at("].concat(),
            ["markup", "_at("].concat(),
            [" render", "(&"].concat(),
        ] {
            assert!(
                !source.contains(&forbidden),
                "{name} draws a page by itself: {forbidden}"
            );
        }
    }
}
