//! Markdown preview rendering (RFC-045).
//!
//! Converts source ranges to HTML for read-only display. Implemented with a
//! manual event walker over the pulldown-cmark parser so no additional
//! feature flags or C build-script dependencies are required.
//!
//! Supported elements: headings H1-H6, paragraphs, bold, italic, inline code,
//! fenced code blocks, unordered and ordered lists, block quotes, links,
//! horizontal rules, hard/soft breaks, strikethrough, tables.
//!
//! The source-preservation invariant is unaffected: this module is read-only.

use pulldown_cmark::{Alignment, Event, HeadingLevel, LinkType, Options, Parser, Tag, TagEnd};

// ── helpers ───────────────────────────────────────────────────────────────────

/// Escapes HTML special characters in text content.
fn html_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// RFC-064 §4.2: whether `url` is safe to render as a link/image
/// destination in the preview's WebView. Allows `http`, `https`,
/// `mailto`, and scheme-less destinations (relative paths, and in-page
/// fragments like `#section`) — deliberately excludes every other
/// scheme, `data:` most of all: `data:text/html` is itself a script
/// vector, not merely an unusual one.
///
/// A destination with no scheme at all, or with a prefix that isn't
/// shaped like a URI scheme (RFC 3986: a letter, then letters/digits/`+`/
/// `-`/`.`, then `:`), is treated as scheme-less and allowed — the
/// allow-list below is what actually excludes anything dangerous, so
/// erring permissive here only affects whether an ordinary relative path
/// is recognised as one, never whether `javascript:`/`data:` gets through.
fn is_allowed_destination(url: &str) -> bool {
    // Decide on what a browser will read, not on the bytes as written: `java<TAB>script:` and
    // `  javascript:` are `javascript:` to a WebView (the same reading as `image_destination`).
    let url = as_a_browser_reads_it(url);
    let url = url.as_str();
    let Some(colon) = url.find(':') else {
        return true; // no scheme: relative path or bare fragment
    };
    let scheme = &url[..colon];
    let looks_like_a_scheme = scheme.starts_with(|c: char| c.is_ascii_alphabetic())
        && scheme
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '-' | '.'));
    if !looks_like_a_scheme {
        return true;
    }
    matches!(
        scheme.to_ascii_lowercase().as_str(),
        "http" | "https" | "mailto"
    )
}

/// What the preview does with an image, by where its destination points (RFC-064 §9e.1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImageDestination {
    /// A relative reference with no scheme and no authority: a path, with or without a
    /// fragment. It resolves against the document's own origin, never the network. Shown at once.
    Local,
    /// Anything that can reach another host: `http:`, `https:`, and every scheme-relative
    /// spelling (`//host`, `\\host`, `/\host`, `\/host`). Waits for the reader (§9d), and **so
    /// does anything this function cannot classify**.
    Remote,
    /// What H2 drops (`javascript:`, `data:`, `file:`, ...): the image gets no `src` at all.
    Refused,
}

/// A URL as a browser reads it before it parses it (WHATWG URL, basic URL parser): leading and
/// trailing C0 controls and spaces are stripped, and every tab and line break is removed wherever
/// it is. `java<TAB>script:` is the scheme `javascript` to a WebView.
fn as_a_browser_reads_it(url: &str) -> String {
    url.trim_matches(|c: char| c <= ' ')
        .chars()
        .filter(|c| !matches!(c, '\t' | '\n' | '\r'))
        .collect()
}

/// The scheme of `url` as a browser finds it: a letter, then letters, digits, `+`, `-` or `.`, up
/// to the first colon. Anything else before the colon means no scheme: the reference is relative.
fn scheme_of(url: &str) -> Option<&str> {
    let scheme = &url[..url.find(':')?];
    let mut chars = scheme.chars();
    let first = chars.next()?;
    (first.is_ascii_alphabetic()
        && chars.all(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '-' | '.')))
    .then_some(scheme)
}

/// Classifies an image's destination (RFC-064 §9e.1). One function, and the only decision about it.
/// **Local only by an allow list**: what is unclear is remote.
pub fn image_destination(url: &str) -> ImageDestination {
    let read = as_a_browser_reads_it(url);
    // Two slashes of either kind start an authority (a browser reads `\` as `/`). On Windows the
    // page's own base is an http origin, so these are network fetches there.
    let mut first_two = read.chars().take(2);
    if matches!(
        (first_two.next(), first_two.next()),
        (Some('/' | '\\'), Some('/' | '\\'))
    ) {
        return ImageDestination::Remote;
    }
    match scheme_of(&read) {
        None => ImageDestination::Local,
        // What H2 allows and is not local: remote. `mailto:` cannot be fetched as an image, but it
        // is not a local path either, so it waits with the rest.
        Some(scheme)
            if ["http", "https", "mailto"]
                .iter()
                .any(|s| scheme.eq_ignore_ascii_case(s)) =>
        {
            ImageDestination::Remote
        }
        Some(_) => ImageDestination::Refused,
    }
}

/// Whether remote images are shown or wait for the reader (RFC-064 §9e.4). Chosen by the caller,
/// never global; the UI passes `Wait` until the reader asks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RemoteImages<'a> {
    /// A remote image renders as a visible placeholder in words, with its alt text and URL as plain
    /// text. `label` is the placeholder's sentence ("Remote image not loaded") in the reader's
    /// language: this crate has no locale, so the caller hands it the words.
    Wait { label: &'a str },
    /// A remote image renders as the `<img>` the document wrote.
    Load,
}

/// A rendered preview and what the reader may want to know about it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Preview {
    pub html: String,
    /// How many images in it are remote, whether they were loaded or are waiting.
    pub remote_images: usize,
}

fn heading_tag(level: HeadingLevel) -> u8 {
    match level {
        HeadingLevel::H1 => 1,
        HeadingLevel::H2 => 2,
        HeadingLevel::H3 => 3,
        HeadingLevel::H4 => 4,
        HeadingLevel::H5 => 5,
        HeadingLevel::H6 => 6,
    }
}

// ── rendering ─────────────────────────────────────────────────────────────────

fn render_html(markdown: &str, images: RemoteImages) -> Preview {
    let opts = Options::ENABLE_TABLES
        | Options::ENABLE_FOOTNOTES
        | Options::ENABLE_STRIKETHROUGH
        | Options::ENABLE_TASKLISTS;

    let parser = Parser::new_ext(markdown, opts);
    let mut out = String::with_capacity(markdown.len() * 2);
    // Track table column alignment for rendering <th>/<td> cells.
    let mut table_alignments: Vec<Alignment> = Vec::new();
    let mut table_col: usize = 0;
    let mut in_table_head = false;
    // An image being read: its alt text is the text of everything inside it (§9e.3).
    let mut image: Option<ImageUnderRead> = None;
    let mut remote_images = 0;

    for event in parser {
        if let Some(read) = image.as_mut() {
            match event {
                Event::End(TagEnd::Image) if read.nested == 0 => {
                    let finished = image.take().expect("an image was being read");
                    out.push_str(&finished.render(images, &mut remote_images));
                }
                Event::Start(Tag::Image { .. }) => read.nested += 1,
                Event::End(TagEnd::Image) => read.nested -= 1,
                Event::Text(t) | Event::Code(t) | Event::Html(t) | Event::InlineHtml(t) => {
                    read.alt.push_str(&t)
                }
                Event::SoftBreak | Event::HardBreak => read.alt.push(' '),
                _ => {}
            }
            continue;
        }
        match event {
            // ── block elements ────────────────────────────────────────────────
            Event::Start(Tag::Paragraph) => out.push_str("<p>"),
            Event::End(TagEnd::Paragraph) => out.push_str("</p>\n"),

            Event::Start(Tag::Heading { level, .. }) => {
                let n = heading_tag(level);
                out.push_str(&format!("<h{n}>"));
            }
            Event::End(TagEnd::Heading(level)) => {
                let n = heading_tag(level);
                out.push_str(&format!("</h{n}>\n"));
            }

            Event::Start(Tag::BlockQuote(_kind)) => out.push_str("<blockquote>\n"),
            Event::End(TagEnd::BlockQuote(_)) => out.push_str("</blockquote>\n"),

            Event::Start(Tag::CodeBlock(_)) => out.push_str("<pre><code>"),
            Event::End(TagEnd::CodeBlock) => out.push_str("</code></pre>\n"),

            Event::Start(Tag::List(None)) => out.push_str("<ul>\n"),
            Event::End(TagEnd::List(false)) => out.push_str("</ul>\n"),
            Event::Start(Tag::List(Some(_start))) => out.push_str("<ol>\n"),
            Event::End(TagEnd::List(true)) => out.push_str("</ol>\n"),

            Event::Start(Tag::Item) => out.push_str("<li>"),
            Event::End(TagEnd::Item) => out.push_str("</li>\n"),

            Event::Rule => out.push_str("<hr>\n"),

            // ── tables ────────────────────────────────────────────────────────
            Event::Start(Tag::Table(alignments)) => {
                table_alignments = alignments.clone();
                out.push_str("<table>\n");
            }
            Event::End(TagEnd::Table) => out.push_str("</table>\n"),

            Event::Start(Tag::TableHead) => {
                in_table_head = true;
                out.push_str("<thead><tr>\n");
            }
            Event::End(TagEnd::TableHead) => {
                in_table_head = false;
                out.push_str("</tr></thead>\n<tbody>\n");
                table_col = 0;
            }
            Event::Start(Tag::TableRow) => {
                out.push_str("<tr>\n");
                table_col = 0;
            }
            Event::End(TagEnd::TableRow) => out.push_str("</tr>\n"),

            Event::Start(Tag::TableCell) => {
                let tag = if in_table_head { "th" } else { "td" };
                let align = match table_alignments.get(table_col) {
                    Some(Alignment::Left) => " style=\"text-align:left\"",
                    Some(Alignment::Right) => " style=\"text-align:right\"",
                    Some(Alignment::Center) => " style=\"text-align:center\"",
                    _ => "",
                };
                out.push_str(&format!("<{tag}{align}>"));
            }
            Event::End(TagEnd::TableCell) => {
                let tag = if in_table_head { "th" } else { "td" };
                out.push_str(&format!("</{tag}>\n"));
                table_col += 1;
            }

            // ── inline elements ───────────────────────────────────────────────
            Event::Start(Tag::Strong) => out.push_str("<strong>"),
            Event::End(TagEnd::Strong) => out.push_str("</strong>"),

            Event::Start(Tag::Emphasis) => out.push_str("<em>"),
            Event::End(TagEnd::Emphasis) => out.push_str("</em>"),

            Event::Start(Tag::Strikethrough) => out.push_str("<del>"),
            Event::End(TagEnd::Strikethrough) => out.push_str("</del>"),

            Event::Start(Tag::Link {
                link_type,
                dest_url,
                title,
                ..
            }) => {
                // RFC-064 §4.2: a disallowed scheme (javascript:, data:,
                // vbscript:, ...) drops only the destination attribute —
                // the link text (and title, if any) still render, just
                // as unlinked text wrapped in an otherwise-inert <a>.
                let href_attr = if is_allowed_destination(&dest_url) {
                    format!(" href=\"{}\"", html_escape(&dest_url))
                } else {
                    String::new()
                };
                let is_plain = link_type == LinkType::Autolink
                    || link_type == LinkType::Email
                    || title.is_empty();
                if is_plain {
                    out.push_str(&format!("<a{href_attr}>"));
                } else {
                    let t = html_escape(&title);
                    out.push_str(&format!("<a{href_attr} title=\"{t}\">"));
                }
            }
            Event::End(TagEnd::Link) => out.push_str("</a>"),

            Event::Start(Tag::Image {
                dest_url, title, ..
            }) => {
                image = Some(ImageUnderRead {
                    dest: dest_url.to_string(),
                    title: title.to_string(),
                    alt: String::new(),
                    nested: 0,
                });
            }

            // ── text ──────────────────────────────────────────────────────────
            Event::Text(text) => out.push_str(&html_escape(&text)),
            Event::Code(code) => {
                out.push_str("<code>");
                out.push_str(&html_escape(&code));
                out.push_str("</code>");
            }
            Event::Html(raw) | Event::InlineHtml(raw) => {
                // RFC-064 §4.1: show authored HTML as text, never render it.
                // The preview is injected into the app's own WebView via
                // `dangerous_inner_html` (`crates/app/src/components/preview_pane.rs`) —
                // passing raw markup through unchanged would execute
                // whatever script tags or event-handler attributes a
                // document's author (not necessarily this user) wrote,
                // inside the same process as the open document. The
                // preview is a reading aid for structure, not a browser;
                // a user who wants their HTML rendered as HTML has the
                // raw source view and an external tool.
                out.push_str(&html_escape(&raw));
            }
            Event::SoftBreak => out.push('\n'),
            Event::HardBreak => out.push_str("<br>\n"),

            Event::TaskListMarker(checked) => {
                if checked {
                    out.push_str("<input type=\"checkbox\" checked disabled> ");
                } else {
                    out.push_str("<input type=\"checkbox\" disabled> ");
                }
            }

            // Ignore footnote definitions in preview for simplicity.
            _ => {}
        }
    }
    Preview {
        html: out,
        remote_images,
    }
}

/// An image whose events are still arriving: `![alt](dest "title")` is a start, the alt text as
/// ordinary inline events, and an end.
struct ImageUnderRead {
    dest: String,
    title: String,
    alt: String,
    /// Images inside this one's alt text (`![a ![b](c)](d)`): their text is part of the alt.
    nested: usize,
}

impl ImageUnderRead {
    /// The HTML for this image, adding one to `remote` if it is remote. Everything from the
    /// document is escaped here (RFC-064 §4.1), the destination in the placeholder too.
    fn render(&self, images: RemoteImages, remote: &mut usize) -> String {
        let alt = html_escape(&self.alt);
        let title = if self.title.is_empty() {
            String::new()
        } else {
            format!(" title=\"{}\"", html_escape(&self.title))
        };
        let shown = || {
            format!(
                "<img src=\"{}\" alt=\"{alt}\"{title}>",
                html_escape(&self.dest)
            )
        };
        match image_destination(&self.dest) {
            ImageDestination::Refused => format!("<img alt=\"{alt}\"{title}>"),
            ImageDestination::Local => shown(),
            ImageDestination::Remote => {
                *remote += 1;
                match images {
                    RemoteImages::Load => shown(),
                    RemoteImages::Wait { label } => {
                        // A statement in words, not a gap (§9e.2): plain, selectable text. The
                        // URL is text: not a link, and not an `<img>`, so nothing about it fetches.
                        let alt_part = if self.alt.is_empty() {
                            String::new()
                        } else {
                            format!(" <span class=\"remote-image-alt\">{alt}</span>")
                        };
                        format!(
                            "<span class=\"remote-image\"><span class=\"remote-image-label\">{}</span>{alt_part} <span class=\"remote-image-url\">{}</span></span>",
                            html_escape(label),
                            html_escape(&self.dest)
                        )
                    }
                }
            }
        }
    }
}

// ── public API ────────────────────────────────────────────────────────────────

/// Returns the focused section body rendered as HTML, or `None` when the
/// node does not exist in the outline. Remote images wait or load as `images` says.
pub fn section_html(
    doc: &crate::Document,
    id: crate::NodeId,
    images: RemoteImages,
) -> Option<String> {
    section_preview(doc, id, images).map(|p| p.html)
}

/// [`section_html`] with how many of its images are remote, so the UI can say how many wait.
pub fn section_preview(
    doc: &crate::Document,
    id: crate::NodeId,
    images: RemoteImages,
) -> Option<Preview> {
    let node = doc.outline().node(id)?;
    let body = doc.source().get(node.body_range.as_range())?;
    Some(render_html(body, images))
}

/// Returns the full document rendered as a single HTML string, headings
/// included. Useful for whole-document export or reference.
pub fn document_html(doc: &crate::Document, images: RemoteImages) -> String {
    render_html(doc.source(), images).html
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Document;

    const WAIT: RemoteImages<'static> = RemoteImages::Wait {
        label: "Remote image not loaded",
    };

    fn doc(md: &str) -> Document {
        Document::parse(md.to_string()).unwrap()
    }

    #[test]
    fn section_html_renders_bold() {
        let d = doc("# A\nHello **world**\n");
        let id = d.outline().root().children[0];
        let html = section_html(&d, id, WAIT).unwrap();
        assert!(html.contains("<strong>world</strong>"), "{html}");
    }

    #[test]
    fn document_html_includes_heading() {
        let d = doc("# Title\nbody\n");
        let html = document_html(&d, WAIT);
        assert!(html.contains("<h1>Title</h1>"), "{html}");
    }

    #[test]
    fn empty_body_yields_empty_or_minimal_html() {
        let d = doc("# A\n");
        let id = d.outline().root().children[0];
        let html = section_html(&d, id, WAIT).unwrap();
        assert!(html.trim().is_empty() || html.contains("<p>"), "{html}");
    }

    #[test]
    fn unknown_node_returns_none() {
        let d = doc("# A\n");
        assert!(section_html(&d, crate::NodeId(999_999_999), WAIT).is_none());
    }

    #[test]
    fn japanese_body_does_not_panic() {
        let d = doc("# 日本語\n東京は日本の首都です。\n");
        let id = d.outline().root().children[0];
        let html = section_html(&d, id, WAIT).unwrap();
        assert!(html.contains("東京"), "{html}");
    }

    #[test]
    fn code_fence_renders_pre_code() {
        let d = doc("# A\n```rust\nfn main() {}\n```\n");
        let id = d.outline().root().children[0];
        let html = section_html(&d, id, WAIT).unwrap();
        assert!(html.contains("<pre><code>"), "{html}");
    }

    #[test]
    fn html_escapes_angle_brackets() {
        let d = doc("# A\n1 < 2 > 0\n");
        let id = d.outline().root().children[0];
        let html = section_html(&d, id, WAIT).unwrap();
        assert!(html.contains("&lt;"), "{html}");
        assert!(html.contains("&gt;"), "{html}");
        assert!(!html.contains("<2"), "{html}");
    }

    // ── RFC-064: preview HTML sanitization ──────────────────────────────

    /// Markers that must never appear as *live* (unescaped) markup in
    /// rendered output — RFC-064 §5/handoff §6's own list, restricted to
    /// the forms that actually require an unescaped `<` or `"` to matter.
    /// An attribute name like `onerror=` is expected, and safe, to survive
    /// as plain escaped text once its enclosing tag has been turned to
    /// text by H1 — that is the whole point of "renders as text, not as
    /// an element" (acceptance checklist). What must never survive is the
    /// literal, unescaped `<script`/`<iframe` open, or one of our own
    /// generated `href=`/`src=` attributes pointing at a disallowed
    /// scheme — both of which require a real `<` or `"`, not just the
    /// word appearing inside inert text.
    const DANGEROUS_MARKERS: &[&str] = &[
        "<script",
        "<iframe",
        "href=\"javascript:",
        "src=\"javascript:",
        "href=\"data:",
        "src=\"data:",
    ];

    fn assert_no_dangerous_markers(html: &str, source: &str) {
        for marker in DANGEROUS_MARKERS {
            assert!(
                !html.contains(marker),
                "rendered output contains {marker:?} for source {source:?}: {html}"
            );
        }
    }

    /// Table-driven per RFC-064 §5/handoff §6: `section_html` (and, via
    /// `document_html`, the whole-document path) must escape every one of
    /// these vectors rather than render them as live markup, for both the
    /// body of a section and the top-level document text.
    #[test]
    fn dangerous_html_never_reaches_the_rendered_output() {
        const VECTORS: &[&str] = &[
            // RFC-064 §2's own two reproductions, verbatim.
            r#"<img src=x onerror="alert(1)">"#,
            r#"[c](javascript:alert(1))"#,
            // Acceptance checklist's remaining escaping cases.
            r#"<iframe src="https://evil.example"></iframe>"#,
            r#"<script>alert(document.cookie)</script>"#,
            r#"<a href="x" onmouseover="alert(1)">click</a>"#,
            r#"<iframe srcdoc="&lt;script&gt;alert(1)&lt;/script&gt;"></iframe>"#,
            // Acceptance checklist's remaining link/image-scheme cases.
            r#"![i](data:text/html;base64,PHNjcmlwdD5hbGVydCgxKTwvc2NyaXB0Pg==)"#,
            r#"[c](data:text/html;base64,PHNjcmlwdD5hbGVydCgxKTwvc2NyaXB0Pg==)"#,
        ];

        for vector in VECTORS {
            let source = format!("# A\n{vector}\n");
            let d = doc(&source);
            let id = d.outline().root().children[0];
            // Waiting or loaded: the choice never changes what H1 and H2 refuse.
            for images in [WAIT, RemoteImages::Load] {
                let section = section_html(&d, id, images).unwrap();
                assert_no_dangerous_markers(&section, vector);

                let whole = document_html(&d, images);
                assert_no_dangerous_markers(&whole, vector);
            }
        }
    }

    /// Complements the blanket marker check above: the attribute names
    /// (`onerror=`, `onmouseover=`, `srcdoc=`) are expected to survive as
    /// plain text once escaped — this pins that they do so *only* inside
    /// an escaped, inert tag, never a live one.
    #[test]
    fn event_handler_attributes_survive_only_as_escaped_inert_text() {
        let d = doc(
            "# A\n<img src=x onerror=\"alert(1)\">\n\n<a href=\"x\" onmouseover=\"alert(1)\">click</a>\n",
        );
        let id = d.outline().root().children[0];
        let html = section_html(&d, id, WAIT).unwrap();
        assert!(
            html.contains("&lt;img src=x onerror=&quot;alert(1)&quot;&gt;"),
            "{html}"
        );
        assert!(
            html.contains("&lt;a href=&quot;x&quot; onmouseover=&quot;alert(1)&quot;&gt;"),
            "{html}"
        );
        assert_no_dangerous_markers(&html, "onerror=/onmouseover= vectors");
    }

    #[test]
    fn raw_html_block_and_inline_html_render_as_visible_text() {
        let d = doc("# A\n<script>alert(1)</script>\n\nSome <b>bold</b> text.\n");
        let id = d.outline().root().children[0];
        let html = section_html(&d, id, WAIT).unwrap();
        // The tags themselves are visible, escaped text, not live markup.
        assert!(html.contains("&lt;script&gt;"), "{html}");
        assert!(html.contains("&lt;b&gt;"), "{html}");
        assert_no_dangerous_markers(&html, "<script>/<b>");
    }

    /// A browser strips edge spaces and controls and removes tabs and line breaks anywhere before
    /// it reads a scheme, so the link check reads the destination the same way (RFC-064 §4.2).
    #[test]
    fn a_link_scheme_hidden_by_tabs_or_spaces_is_still_refused() {
        for dest in [
            "<java\tscript:alert(1)>",
            "<  javascript:alert(1)>",
            "<java\nscript:alert(1)>",
            "<\u{1}javascript:alert(1)>",
            "<da\tta:text/html,x>",
            // Character references are decoded before the check sees the destination.
            "java&#9;script:alert(1)",
            "&#32;javascript:alert(1)",
        ] {
            let src = format!("# A\n[click me]({dest})\n");
            let d = doc(&src);
            let id = d.outline().root().children[0];
            let html = section_html(&d, id, WAIT).unwrap();
            assert!(!html.contains("href"), "{src:?} kept an href: {html}");
            assert!(html.contains("click me"), "{html}");
        }
        // A relative link and an https link are untouched by the reading.
        for (dest, href) in [
            ("notes.md", "href=\"notes.md\""),
            ("https://x.example/", "href=\"https://x.example/\""),
        ] {
            let d = doc(&format!("# A\n[x]({dest})\n"));
            let id = d.outline().root().children[0];
            let html = section_html(&d, id, WAIT).unwrap();
            assert!(html.contains(href), "{dest}: {html}");
        }
    }

    #[test]
    fn javascript_scheme_link_drops_the_href_but_keeps_the_text() {
        let d = doc("# A\n[click me](javascript:alert(1))\n");
        let id = d.outline().root().children[0];
        let html = section_html(&d, id, WAIT).unwrap();
        assert!(!html.contains("javascript:"), "{html}");
        assert!(html.contains("click me"), "{html}");
    }

    #[test]
    fn data_scheme_image_drops_the_src() {
        // RFC-064 §9e.3: this test recorded that the alt text was never captured (`Tag::Image`'s
        // `title` is the optional `"title"` in `![alt](url "title")`, and the alt text spilled out
        // as body text). It is re-aimed, not removed: the `src` is still dropped, and now the alt
        // text is where it belongs.
        let d = doc("# A\n![evil](data:text/html;base64,PHNjcmlwdD5hbGVydCgxKTwvc2NyaXB0Pg==)\n");
        let id = d.outline().root().children[0];
        for images in [WAIT, RemoteImages::Load] {
            let html = section_html(&d, id, images).unwrap();
            assert!(!html.contains("data:"), "{html}");
            assert!(html.contains("<img alt=\"evil\">"), "{html}");
        }
    }

    #[test]
    fn allowed_link_schemes_still_render_their_destination() {
        for (source, expected_href) in [
            ("[a](http://example.com)", "href=\"http://example.com\""),
            ("[a](https://example.com)", "href=\"https://example.com\""),
            (
                "[a](mailto:person@example.com)",
                "href=\"mailto:person@example.com\"",
            ),
            ("[a](relative/path.md)", "href=\"relative/path.md\""),
            ("[a](#fragment)", "href=\"#fragment\""),
        ] {
            let d = doc(&format!("# A\n{source}\n"));
            let id = d.outline().root().children[0];
            let html = section_html(&d, id, WAIT).unwrap();
            assert!(
                html.contains(expected_href),
                "expected {expected_href:?} in rendered output for {source:?}: {html}"
            );
        }
    }

    #[test]
    fn allowed_image_scheme_still_renders_its_source_once_the_reader_asks() {
        let d = doc("# A\n![alt text](https://example.com/pic.png)\n");
        let id = d.outline().root().children[0];
        let html = section_html(&d, id, RemoteImages::Load).unwrap();
        assert!(
            html.contains("<img src=\"https://example.com/pic.png\" alt=\"alt text\">"),
            "{html}"
        );
    }

    #[test]
    fn source_text_is_byte_identical_across_a_preview_render() {
        let source = "# A\n<img src=x onerror=\"alert(1)\">\n\n[c](javascript:alert(1))\n";
        let d = doc(source);
        let _ = document_html(&d, WAIT);
        let _ = section_html(&d, d.outline().root().children[0], WAIT);
        assert_eq!(
            d.source(),
            source,
            "rendering the preview must never mutate the stored source"
        );
    }
}
