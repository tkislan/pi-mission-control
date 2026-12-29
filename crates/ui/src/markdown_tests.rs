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
