use peisar::{Mark, MarkOptions};

#[derive(serde::Deserialize)]
struct CommonMarkSpecs {
    pub markdown: String,
    pub html: String,
    pub example: u32,
    #[allow(unused)]
    pub start_line: u32,
    #[allow(unused)]
    pub end_line: u32,
    pub section: String,
}

// Run CommonMark with extension features disabled
fn common_mark_parser(code: &str) -> String {
    let options = MarkOptions {
        fragment: Some(true),
        heading_ids: Some(false),
        file_name: None,
        gfm: Some(false),
        kramdown: Some(false),
    };
    let mut peisar = Mark::new(format!("\n{code}"), Some(options));
    peisar.html()
}

fn get_common_mark_specs() -> Vec<CommonMarkSpecs> {
    let txt = std::fs::read_to_string("specs/common_mark/v0_31_2.json").unwrap();
    let specs: Vec<CommonMarkSpecs> = serde_json::from_str(&txt).unwrap();
    specs
}

// ================================================
// 1.
// Basic syntax: Tabs, Backslash escapes, Entity and numeric character references.
// Status : Fixed
// ================================================
#[test]
fn basic_syntax_v0_31_2() {
    let specs = get_common_mark_specs();
    for spec in specs {
        let section = spec.section.clone();
        if section == "Tabs"
            || section == "Backslash escapes"
            || section == "Entity and numeric character references"
        {
            let input = spec.markdown;
            let example = spec.example;
            let expected = common_mark_parser(&input);
            let actual = spec.html;
            assert_eq!(expected.clone(), actual.clone());
            println!("Tests passed for common-mark spec example {example}")
        }
    }
}
// =========================================================
// 2.
// Simple block elements:
// Blank lines, Paragraphs, ATX headings, Setext headings,
// Thematic breaks, Indented code blocks, Fenced code blocks.
// Status : Fixed
// ==========================================================
#[test]
fn simple_blocks_v0_31_2() {
    let specs = get_common_mark_specs();
    for spec in specs {
        let section = spec.section.clone();
        if section == "Blank lines"
            || section == "Paragraphs"
            || section == "ATX headings"
            || section == "Setext headings"
            || section == "Thematic breaks"
            || section == "Indented code blocks"
            || section == "Fenced code blocks"
        {
            let input = spec.markdown;
            let example = spec.example;
            let expected = common_mark_parser(&input);
            let actual = spec.html;
            assert_eq!(expected.clone(), actual.clone());
            println!("Tests passed for common-mark spec example {example}")
        }
    }
}
// =========================================================
// 3.
// Block containers:
// Block quotes, List items, Lists.
// Keep list items and lists together; they’re closely related.
// Status : Fixed
// ==========================================================
#[test]
fn block_containers_v0_31_2() {
    let specs = get_common_mark_specs();
    for spec in specs {
        let section = spec.section.clone();
        if section == "Block quotes" || section == "List items" || section == "Lists" {
            let input = spec.markdown;
            let example = spec.example;
            let expected = common_mark_parser(&input);
            let actual = spec.html;
            assert_eq!(expected.clone(), actual.clone());
            println!("Tests passed for common-mark spec example {example}")
        }
    }
}
// =========================================================
// 4.
// HTML blocks: HTML blocks
// This is substantial enough to tackle separately.
// Status : Fixed
// ==========================================================
#[test]
fn html_blocks_v0_31_2() {
    let specs = get_common_mark_specs();
    for spec in specs {
        let section = spec.section.clone();
        if section == "HTML blocks" {
            let input = spec.markdown;
            let example = spec.example;
            let expected = common_mark_parser(&input);
            let actual = spec.html;
            assert_eq!(expected.clone(), actual.clone());
            println!("Tests passed for common-mark spec example {example}")
        }
    }
}
// =========================================================
// 5.
// Inline parsing:
// Code spans, Emphasis and strong emphasis, Links, Images, Autolinks,
// Raw HTML, Hard line breaks, Soft line breaks, Textual content
// ==========================================================
#[test]
fn inline_parsing_v0_31_2() {
    let specs = get_common_mark_specs();
    for spec in specs {
        let section = spec.section.clone();
        if section == "Code spans"
            || section == "Emphasis and strong emphasis"
            || section == "Links"
            || section == "Images"
            || section == "Autolinks"
            || section == "Raw HTML"
            || section == "Hard line breaks"
            || section == "Soft line breaks"
            || section == "Textual content"
        {
            let input = spec.markdown;
            let example = spec.example;
            let expected = common_mark_parser(&input);
            let actual = spec.html;
            assert_eq!(expected.clone(), actual.clone());
            println!("Tests passed for common-mark spec example {example}")
        }
    }
}
