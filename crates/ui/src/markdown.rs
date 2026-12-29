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
    LinkFormatter::format_document(document, &options, &mut html)
        .expect("writing to a string can't fail");
    html
}

create_formatter!(LinkFormatter, {
    NodeValue::Link(ref link) | NodeValue::Image(ref link) => |context, entering| {
        if !is_web_address(&link.url) {
            return Ok(ChildRendering::HTML);
        }
        if entering {
            context.write_str("<a target=\"_blank\" rel=\"noopener noreferrer\" href=\"")?;
            context.escape_href(&link.url)?;
            context.write_str("\">")?;
        } else {
            context.write_str("</a>")?;
        }
    },
});

fn is_web_address(url: &str) -> bool {
    url.starts_with("https://") || url.starts_with("http://")
}

#[cfg(test)]
#[path = "markdown_tests.rs"]
mod tests;
