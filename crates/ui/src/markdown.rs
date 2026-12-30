use std::fmt::Write;

use comrak::html::ChildRendering;
use comrak::nodes::NodeValue;
use comrak::{Arena, Options, create_formatter, parse_document};
use dioxus::prelude::*;

/// An agent's text in Markdown, which can't run or load anything.
#[component]
pub fn Markdown(text: String) -> Element {
    rsx! {
        div {
            "data-testid": "session-text",
            class: "prose max-w-none wrap-anywhere prose-table:block prose-table:overflow-x-auto prose-th:wrap-normal",
            dangerous_inner_html: to_html(&text),
        }
    }
}

fn to_html(text: &str) -> String {
    let mut options = Options::default();
    options.extension.table = true;
    options.extension.strikethrough = true;
    options.extension.tasklist = true;
    options.extension.autolink = true;

    let arena = Arena::new();
    let document = parse_document(&arena, text, &options);
    let mut html = String::new();
    LinkFormatter::format_document(document, &options, &mut html, 0)
        .expect("writing to a string can't fail");
    html
}

// HTML has no links inside links, so only the outermost one is written.
create_formatter!(LinkFormatter<usize>, {
    NodeValue::Link(ref link) | NodeValue::Image(ref link) => |context, node, entering| {
        if !is_web_address(&link.url) {
            return Ok(ChildRendering::HTML);
        }
        if entering {
            if context.user == 0 {
                context.write_str("<a target=\"_blank\" rel=\"noopener noreferrer\" href=\"")?;
                context.escape_href(&link.url)?;
                context.write_str("\">")?;
            }
            if node.first_child().is_none() {
                context.escape(&link.url)?;
            }
            context.user += 1;
        } else {
            context.user -= 1;
            if context.user == 0 {
                context.write_str("</a>")?;
            }
        }
    },
});

fn is_web_address(url: &str) -> bool {
    let url = url.to_ascii_lowercase();
    url.starts_with("https://") || url.starts_with("http://")
}

#[cfg(test)]
#[path = "markdown_tests.rs"]
mod tests;
