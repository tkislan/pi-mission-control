use super::*;

#[test]
fn lets_no_script_or_image_through_and_links_to_the_image() {
    let html = to_html(
        "<script>a()</script>\n\n\
        <img src=x onerror=a()>\n\n\
        [b](javascript:a()) ![c](https://c.example/c.png)",
    );

    for refused in ["<script", "<img", "onerror", "javascript:"] {
        assert!(!html.contains(refused), "{refused} in {html}");
    }
    let link =
        r#"<a target="_blank" rel="noopener noreferrer" href="https://c.example/c.png">c</a>"#;
    assert!(html.contains(link), "{html}");
}

#[test]
fn keeps_a_quote_inside_the_address_of_a_link() {
    let html = to_html(r#"[a](<https://a.example/" onfocus="a()>)"#);

    let address = r#"href="https://a.example/%22%20onfocus=%22a()""#;
    assert!(html.contains(address), "{html}");
}

#[test]
fn shows_an_image_inside_a_link_as_the_label_of_that_link() {
    let html = to_html("[![Build](https://a.example/badge.svg) passing](https://a.example/build)");

    let link = r#"<a target="_blank" rel="noopener noreferrer" href="https://a.example/build">Build passing</a>"#;
    assert_eq!(html, format!("<p>{link}</p>\n"));
}

#[test]
fn shows_the_escaped_address_of_an_image_without_a_description_inside_a_link() {
    let html =
        to_html(r#"[![](<https://a.example/?a=1&b="\<img src=x\>>)](https://a.example/build)"#);

    let link = r#"href="https://a.example/build">https://a.example/?a=1&amp;b=&quot;&lt;img src=x&gt;</a>"#;
    assert!(html.contains(link), "{html}");
}

#[test]
fn links_to_an_address_with_its_scheme_in_capitals() {
    let html = to_html("[a](HTTP://a.example)");

    let address = r#"href="HTTP://a.example""#;
    assert!(html.contains(address), "{html}");
}
