use peisar::{Peisar, PeisarOptions};

fn render(markdown: &str, hid: bool) -> String {
    let options = PeisarOptions {
        fragment: Some(true),
        gfm: Some(false),
        kramdown: Some(false),
        heading_ids: Some(hid),
        ..Default::default()
    };
    Peisar::new(markdown.to_string(), Some(options)).html()
}
#[test]
fn render_with_hid() {
    let html = render("# Heading 1", true);
    assert!(html.contains("id=\"heading-1\""));
}

#[test]
fn render_without_hid() {
    let html = render("# Heading 1", false);
    assert!(!html.contains("id=\""));
}

#[test]
fn render_with_duplicate_heading_ids() {
    let html = render(
        "# Repeated Heading\n# Repeated Heading\n## Repeated Heading",
        true,
    );
    assert!(html.contains("<h1 id=\"repeated-heading\">"));
    assert!(html.contains("<h1 id=\"repeated-heading-1\">"));
    assert!(html.contains("<h2 id=\"repeated-heading-2\">"));
}

#[test]
fn render_heading_id_from_formatted_text() {
    let html = render("# Hello, **world** and `code`!", true);
    assert!(html.contains("<h1 id=\"hello-world-and-code\">"));
}
