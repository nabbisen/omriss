//! RFC-064 §9e: remote images wait for the reader.
//!
//! The classifier's cases (§9e.1), the placeholder (§9e.2), the alt text (§9e.3), the count
//! (§9e.4), and one property: while images wait, nothing the renderer writes can make the page
//! fetch from another host, whatever the document says.

use omriss_core::{
    Document, ImageDestination, RemoteImages, document_html, image_destination, section_html,
    section_preview,
};
use proptest::prelude::*;

const LABEL: &str = "Remote image not loaded";
const WAIT: RemoteImages<'static> = RemoteImages::Wait { label: LABEL };

fn first_section(source: &str) -> (Document, omriss_core::NodeId) {
    let d = Document::parse(source.to_string()).unwrap();
    let id = d.outline().root().children[0];
    (d, id)
}

fn waiting(markdown: &str) -> String {
    let (d, id) = first_section(&format!("# A\n{markdown}\n"));
    section_html(&d, id, WAIT).unwrap()
}

fn loaded(markdown: &str) -> String {
    let (d, id) = first_section(&format!("# A\n{markdown}\n"));
    section_html(&d, id, RemoteImages::Load).unwrap()
}

// ── §9e.1 the classifier ─────────────────────────────────────────────────────

#[test]
fn relative_paths_and_fragments_are_local() {
    for url in [
        "pic.png",
        "./pic.png",
        "../up/pic.png",
        "images/pic.png",
        "/rooted/pic.png",
        "#frag",
        "pic.png#frag",
        "a b.png",
        "名前.png",
        "dir/with:colon-after-slash.png",
        "",
    ] {
        assert_eq!(image_destination(url), ImageDestination::Local, "{url:?}");
    }
}

#[test]
fn network_schemes_in_any_case_are_remote() {
    for url in [
        "http://example.com/x.png",
        "https://example.com/x.png",
        "HTTP://example.com/x.png",
        "HtTpS://example.com/x.png",
        "http:example.com/x.png",
        "https:/example.com/x.png",
        "mailto:a@example.com",
    ] {
        assert_eq!(image_destination(url), ImageDestination::Remote, "{url:?}");
    }
}

#[test]
fn scheme_relative_and_backslash_spellings_are_remote() {
    for url in [
        "//host/x.png",
        "\\\\host\\x.png",
        "/\\host/x.png",
        "\\/host/x.png",
        "///host/x.png",
    ] {
        assert_eq!(image_destination(url), ImageDestination::Remote, "{url:?}");
    }
}

#[test]
fn a_browser_ignores_tabs_newlines_and_edge_whitespace_so_the_classifier_does_too() {
    for url in [
        " http://host/x.png",
        "\thttp://host/x.png",
        "ht\ttp://host/x.png",
        "http\n://host/x.png",
        "/\t/host/x.png",
        "\\\r\n/host/x.png",
        "\u{1}//host/x.png",
    ] {
        assert_eq!(image_destination(url), ImageDestination::Remote, "{url:?}");
    }
    for url in [
        "java\tscript:alert(1)",
        " javascript:alert(1)",
        "da\nta:text/html,x",
    ] {
        assert_eq!(image_destination(url), ImageDestination::Refused, "{url:?}");
    }
}

#[test]
fn what_h2_drops_is_refused() {
    for url in [
        "javascript:alert(1)",
        "JavaScript:alert(1)",
        "vbscript:x",
        "data:text/html;base64,AAAA",
        "file:///etc/passwd",
        "ftp://host/x.png",
        "blob:https://host/uuid",
        "about:blank",
        "x-unknown:thing",
    ] {
        assert_eq!(image_destination(url), ImageDestination::Refused, "{url:?}");
    }
}

// ── §9e.2 the placeholder ────────────────────────────────────────────────────

#[test]
fn a_waiting_remote_image_is_a_statement_in_words_with_its_alt_and_url_as_text() {
    let html = waiting("![a diagram](https://example.com/d.png)");
    assert!(!html.contains("<img"), "{html}");
    assert!(!html.contains("src="), "{html}");
    assert!(html.contains(LABEL), "{html}");
    assert!(
        html.contains("<span class=\"remote-image-alt\">a diagram</span>"),
        "{html}"
    );
    assert!(
        html.contains("<span class=\"remote-image-url\">https://example.com/d.png</span>"),
        "{html}"
    );
    // Plain text: the URL is neither a link nor an image.
    assert!(!html.contains("<a "), "{html}");
}

#[test]
fn the_placeholder_escapes_everything_that_came_from_the_document() {
    let html = waiting("![<b>x</b> \"q\"](https://e.example/\"><script>alert(1)</script>.png)");
    assert!(!html.contains("<script"), "{html}");
    assert!(!html.contains("<b>"), "{html}");
    assert!(html.contains("&lt;b&gt;x&lt;/b&gt;"), "{html}");
    assert!(
        html.contains("https://e.example/&quot;&gt;&lt;script&gt;alert(1)&lt;/script&gt;.png"),
        "{html}"
    );
}

#[test]
fn the_label_is_escaped_too() {
    let (d, id) = first_section("# A\n![x](http://h/x.png)\n");
    let html = section_html(&d, id, RemoteImages::Wait { label: "<i>no</i>" }).unwrap();
    assert!(html.contains("&lt;i&gt;no&lt;/i&gt;"), "{html}");
    assert!(!html.contains("<i>"), "{html}");
}

#[test]
fn an_image_without_alt_text_has_no_empty_alt_box() {
    let html = waiting("![](https://example.com/d.png)");
    assert!(!html.contains("remote-image-alt"), "{html}");
    assert!(html.contains("remote-image-url"), "{html}");
}

#[test]
fn local_images_show_at_once_and_waiting_does_not_touch_them() {
    let html = waiting("![local](pics/a.png)");
    assert!(
        html.contains("<img src=\"pics/a.png\" alt=\"local\">"),
        "{html}"
    );
    assert!(!html.contains("remote-image"), "{html}");
}

#[test]
fn loading_renders_the_image_the_document_wrote() {
    for url in [
        "http://h/x.png",
        "https://h/x.png",
        "//h/x.png",
        "\\\\h\\x.png",
    ] {
        let html = loaded(&format!("![alt](<{url}>)"));
        assert!(html.contains("<img src=\""), "{url:?}: {html}");
        assert!(!html.contains("remote-image"), "{url:?}: {html}");
    }
}

#[test]
fn refused_images_get_no_src_in_either_mode() {
    for markdown in [
        "![x](javascript:alert(1))",
        "![x](data:text/html;base64,AAAA)",
        "![x](file:///etc/passwd)",
    ] {
        for html in [waiting(markdown), loaded(markdown)] {
            assert!(!html.contains("src="), "{markdown}: {html}");
            assert!(html.contains("<img alt=\"x\">"), "{markdown}: {html}");
        }
    }
}

// ── §9e.3 the alt text ───────────────────────────────────────────────────────

#[test]
fn the_alt_text_is_the_text_inside_the_brackets_and_the_title_stays_a_title() {
    let html = loaded("![the alt](pic.png \"the title\")");
    assert!(
        html.contains("<img src=\"pic.png\" alt=\"the alt\" title=\"the title\">"),
        "{html}"
    );
    // The alt text does not also spill out as body text (the old behaviour).
    assert_eq!(html.matches("the alt").count(), 1, "{html}");
}

#[test]
fn alt_text_is_the_plain_text_of_what_is_inside_it() {
    let html = loaded("![an *emphasised* `code` and **strong** one](pic.png)");
    assert!(
        html.contains("alt=\"an emphasised code and strong one\""),
        "{html}"
    );
}

#[test]
fn an_image_inside_an_images_alt_text_adds_its_text_not_a_second_image() {
    let html = loaded("![outer ![inner](in.png) end](out.png)");
    assert_eq!(html.matches("<img").count(), 1, "{html}");
    assert!(html.contains("alt=\"outer inner end\""), "{html}");
}

#[test]
fn a_line_break_inside_alt_text_is_a_space() {
    let html = loaded("![one\ntwo](pic.png)");
    assert!(html.contains("alt=\"one two\""), "{html}");
}

// ── §9e.4 the count ──────────────────────────────────────────────────────────

#[test]
fn the_count_is_the_remote_images_only_and_is_the_same_waiting_or_loaded() {
    let (d, id) = first_section(
        "# A\n![a](http://h/1.png) ![b](https://h/2.png) ![c](//h/3.png) ![d](<\\\\\\\\h\\\\4.png>) \
         ![e](local.png) ![f](javascript:x)\n",
    );
    let wait = section_preview(&d, id, WAIT).unwrap();
    let load = section_preview(&d, id, RemoteImages::Load).unwrap();
    assert_eq!((wait.remote_images, load.remote_images), (4, 4));
    assert!(wait.html.contains("local.png"));
}

#[test]
fn no_remote_images_means_a_zero_count() {
    let (d, id) = first_section("# A\ntext ![l](a.png) and [link](https://example.com)\n");
    assert_eq!(section_preview(&d, id, WAIT).unwrap().remote_images, 0);
}

#[test]
fn links_are_untouched() {
    // §9e.6: following a link is a deliberate act.
    let html = waiting("[a](https://example.com) [b](//host/p)");
    assert!(html.contains("href=\"https://example.com\""), "{html}");
    assert!(html.contains("href=\"//host/p\""), "{html}");
}

// ── the property: nothing remote is written while images wait ───────────────

/// What a browser reads from a `src` value, written here on its own: not the renderer's
/// function, so a mistake in that one cannot hide in this one.
fn leaves_the_machine(src: &str) -> bool {
    let s: String = src
        .trim_matches(|c: char| c <= ' ')
        .chars()
        .filter(|c| !matches!(c, '\t' | '\n' | '\r'))
        .map(|c| {
            if c == '\\' {
                '/'
            } else {
                c.to_ascii_lowercase()
            }
        })
        .collect();
    s.starts_with("//")
        || s.starts_with("http:")
        || s.starts_with("https:")
        || s.starts_with("mailto:")
}

fn every_src(html: &str) -> Vec<String> {
    let mut found = Vec::new();
    let mut rest = html;
    while let Some(at) = rest.find("src=\"") {
        let after = &rest[at + 5..];
        let end = after.find('"').unwrap_or(after.len());
        found.push(after[..end].to_string());
        rest = &after[end..];
    }
    found
}

fn destination() -> impl Strategy<Value = String> {
    let scheme = prop_oneof![
        Just("http"),
        Just("HTTPS"),
        Just("hTtP"),
        Just("ftp"),
        Just("data"),
        Just("javascript"),
        Just(""),
    ];
    let slashes = prop_oneof![
        Just("//"),
        Just("\\\\"),
        Just("/\\"),
        Just("\\/"),
        Just("/"),
        Just(""),
        Just("\t//"),
        Just("/\t/"),
        Just(" //"),
    ];
    (scheme, slashes, "[a-z./]{0,12}", prop::bool::ANY).prop_map(|(s, sl, rest, colon)| {
        let colon = if colon && !s.is_empty() { ":" } else { "" };
        format!("{s}{colon}{sl}{rest}")
    })
}

proptest! {
    #[test]
    fn while_images_wait_no_generated_document_writes_a_remote_src(
        parts in prop::collection::vec(
            prop_oneof![
                destination().prop_map(|d| format!("![alt](<{d}>)")),
                destination().prop_map(|d| format!("![alt]({d})")),
                destination().prop_map(|d| format!("![a ![b](<{d}>) c](x.png)")),
                destination().prop_map(|d| format!("[ref]: <{d}>\n\n![r][ref]")),
                destination().prop_map(|d| format!("<img src=\"{d}\">")),
                "[ a-z\n]{0,10}".prop_map(|t| t),
            ],
            0..6,
        ),
    ) {
        let source = format!("# A\n{}\n", parts.join("\n\n"));
        let d = Document::parse(source.clone()).unwrap();
        let id = d.outline().root().children[0];
        let section = section_html(&d, id, WAIT).unwrap();
        let whole = document_html(&d, WAIT);
        for html in [&section, &whole] {
            for src in every_src(html) {
                prop_assert!(!leaves_the_machine(&src), "src={src:?} in {html:?} from {source:?}");
            }
            // The literal spellings. `src="http` alone would also refuse a local file called
            // `http-notes.png`, so it is `http:` and `https:`.
            prop_assert!(!html.contains("src=\"http:"), "{html:?} from {source:?}");
            prop_assert!(!html.contains("src=\"https:"), "{html:?} from {source:?}");
            prop_assert!(!html.contains("src=\"//"), "{html:?} from {source:?}");
            // Two backslashes, not one: `\foo.png` is a browser's `/foo.png`, a path on the page's
            // own origin, which is local.
            prop_assert!(!html.contains("src=\"\\\\"), "{html:?} from {source:?}");
        }
    }
}
