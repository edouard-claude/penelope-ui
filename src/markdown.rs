//! Seul le sérialiseur CommonMark peut produire des balises. Le modèle ne
//! contrôle ni le HTML, ni les navigations, ni les chargements de ressources.
use dioxus::prelude::*;
use pulldown_cmark::{Event, Options, Parser, Tag, TagEnd, html};

fn render(source: &str) -> String {
    let opts = Options::ENABLE_TABLES | Options::ENABLE_STRIKETHROUGH;
    let mut links = Vec::new();
    let events = Parser::new_ext(source, opts).filter_map(|event| match event {
        Event::Html(s) | Event::InlineHtml(s) => Some(Event::Text(s)),
        Event::Start(Tag::Image { .. }) | Event::End(TagEnd::Image) => None,
        Event::Start(Tag::Link {
            dest_url,
            link_type,
            ..
        }) => {
            links.push((dest_url, link_type));
            None
        }
        Event::End(TagEnd::Link) => {
            let (url, kind) = links.pop()?;
            (!matches!(kind, pulldown_cmark::LinkType::Autolink)
                && (url.starts_with("https://") || url.starts_with("http://")))
            .then(|| Event::Text(format!(" ({url})").into()))
        }
        Event::SoftBreak => Some(Event::HardBreak),
        other => Some(other),
    });
    let mut out = String::with_capacity(source.len());
    html::push_html(&mut out, events);
    out
}

#[component]
pub(crate) fn Answer(text: String) -> Element {
    rsx! {div{class:"prose", dangerous_inner_html:render(&text)}}
}

#[test]
fn chat_formatting() {
    let html = render(
        "Mon modèle est **local:default_model**.\n\n- *texte*\n- `code`\n\n|a|b|\n|-|-|\n|1|2|\n\n```rust\na < b\n```",
    );
    for fragment in [
        "<strong>local:default_model</strong>",
        "<em>texte</em>",
        "<li>",
        "<code>code</code>",
        "<table>",
        "a &lt; b",
    ] {
        assert!(html.contains(fragment), "{html}");
    }
}
#[test]
fn inert_content() {
    let html = render(
        "<script>alert(1)</script>\n\n<img src=x onerror=alert(1)>\n\n![alt](https://tracker.invalid) [x](javascript:alert) [source](https://example.org) <https://example.net>",
    );
    for banned in ["<img", "<script", "<a ", "tracker.invalid", "javascript:"] {
        assert!(!html.contains(banned), "{html}")
    }
    assert!(html.contains("source (https://example.org)"));
    assert_eq!(html.matches("example.net").count(), 1);
}
