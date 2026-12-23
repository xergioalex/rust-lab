//! Turns Markdown into HTML that is safe to put in a page.

use pulldown_cmark::{CowStr, Event, HeadingLevel, Options, Parser, Tag, TagEnd, html};

/// Only these can be the target of a link. Everything else is refused.
fn is_safe(url: &str) -> bool {
    let start = url.split(['/', '?', '#']).next().unwrap_or("");
    match start.split_once(':') {
        Some((scheme, _)) => ["http", "https", "mailto"]
            .iter()
            .any(|good| scheme.eq_ignore_ascii_case(good)),
        None => true,
    }
}

/// The page already has its own titles, so the ones of the text go below them.
fn lower(level: HeadingLevel) -> HeadingLevel {
    HeadingLevel::try_from((level as usize + 1).min(6)).expect("between 1 and 6")
}

pub fn render(markdown: &str) -> String {
    let options = Options::ENABLE_TABLES | Options::ENABLE_STRIKETHROUGH;
    let events = Parser::new_ext(markdown, options).filter_map(|event| {
        Some(match event {
            // Raw HTML becomes text that people can read and browsers do not run.
            Event::Html(html) | Event::InlineHtml(html) => Event::Text(html),
            Event::Start(Tag::Link {
                link_type,
                dest_url,
                title,
                id,
            }) => {
                let safe = is_safe(&dest_url);
                let dest_url = if safe {
                    dest_url
                } else {
                    CowStr::Borrowed("#refused")
                };
                Event::Start(Tag::Link {
                    link_type,
                    dest_url,
                    title,
                    id,
                })
            }
            // An image would ask another server for a file. Its description stays.
            Event::Start(Tag::Image { .. }) | Event::End(TagEnd::Image) => return None,
            Event::Start(Tag::Heading { level, .. }) => Event::Start(Tag::Heading {
                level: lower(level),
                id: None,
                classes: vec![],
                attrs: vec![],
            }),
            Event::End(TagEnd::Heading(level)) => Event::End(TagEnd::Heading(lower(level))),
            other => other,
        })
    });
    let mut page = String::new();
    html::push_html(&mut page, events);
    page
}

labkit::text_demo!(render);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn writes_ordinary_html() {
        assert_eq!(
            render("Hello **Rust**"),
            "<p>Hello <strong>Rust</strong></p>\n"
        );
    }

    #[test]
    fn hostile_text_stays_text() {
        for attack in [
            "<script>alert(1)</script>",
            "hi <img src=x onerror=alert(1)>",
            "<svg/onload=alert(1)>",
            "<div\nonclick=alert(1)>",
        ] {
            let page = render(attack);
            for tag in ["<script", "<img", "<svg", "<div"] {
                assert!(!page.contains(tag), "{page}");
            }
        }
    }

    #[test]
    fn hostile_links_go_nowhere() {
        for attack in [
            "[x](javascript:alert(1))",
            "[x](JaVaScRiPt:alert(1))",
            "[x](&#106;avascript:alert(1))",
            "[x](java&#9;script:alert(1))",
            "[x](&#1;javascript:alert(1))",
            "[x](data:text/html,hi)",
            "<javascript:alert(1)>",
            "[x]: vbscript:hi\n\n[x]",
        ] {
            let page = render(attack);
            let target = page
                .split("href=\"")
                .nth(1)
                .and_then(|rest| rest.split('"').next());
            assert_eq!(target, Some("#refused"), "{attack} gave {page}");
        }
    }

    #[test]
    fn a_quote_cannot_leave_its_attribute() {
        let page = render("[x](https://a.b \"t\\\" onclick=\\\"alert(1)\")");
        assert!(!page.contains("\" onclick"), "{page}");
        let page = render("```x\" onclick=\"alert(1)\ncode\n```");
        assert!(!page.contains("\" onclick"), "{page}");
    }

    #[test]
    fn good_links_work() {
        for url in [
            "https://rust-lang.org/a:b",
            "/learn",
            "#top",
            "mailto:a@b.co",
            "page?x=1:2",
        ] {
            assert!(render(&format!("[x]({url})")).contains(url));
        }
    }
}
