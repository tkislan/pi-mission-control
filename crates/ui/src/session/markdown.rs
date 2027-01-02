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
            class: "prose max-w-none leading-normal wrap-anywhere *:first:mt-0 *:last:mb-0 prose-headings:text-base prose-p:my-3 prose-ol:my-3 prose-ul:my-3 prose-li:my-1 prose-table:block prose-table:w-fit prose-table:max-w-full prose-table:overflow-x-auto prose-table:rounded-box prose-table:border prose-table:border-base-300 prose-table:bg-base-200 prose-th:border-base-300 prose-th:px-4 prose-th:py-2 prose-th:text-sm prose-th:wrap-normal prose-th:not-first:border-l prose-td:border-base-300 prose-td:px-4 prose-td:py-2 prose-td:not-first:border-l",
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
