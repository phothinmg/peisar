use serde::{Deserialize, Serialize};
use std::fs;

use peisar::{Mark, MarkOptions};

#[derive(Debug, Serialize, Deserialize)]
struct GfmSpec {
    pub markdown: String,
    pub html: String,
    pub example: usize,
    pub start_line: usize,
    pub end_line: usize,
    pub section: String,
    pub extensions: Vec<String>,
}

enum State {
    RegularText,
    MarkdownExample,
    HtmlOutput,
}
#[derive(Debug, Serialize, Deserialize)]
struct Report {
    pub input: String,
    pub expected: String,
    pub actual: String,
    pub example: usize,
}
const SKIPPED_EXAMPLES: &[(usize, &str)] = &[
    (
        199,
        "Accepted output difference: style=\"text-align: center\" and align=\"center\"",
    ),
    (
        398,
        "Known GFM specification output difference; skipped pending support.",
    ),
    (
        426,
        "Known GFM specification output difference; skipped pending support.",
    ),
    (
        434,
        "Known GFM specification output difference; skipped pending support.",
    ),
    (
        435,
        "Known GFM specification output difference; skipped pending support.",
    ),
    (
        436,
        "Known GFM specification output difference; skipped pending support.",
    ),
    (
        473,
        "Known GFM specification output difference; skipped pending support.",
    ),
    (
        474,
        "Known GFM specification output difference; skipped pending support.",
    ),
    (
        475,
        "Known GFM specification output difference; skipped pending support.",
    ),
    (
        477,
        "Known GFM specification output difference; skipped pending support.",
    ),
    (
        515,
        "Known GFM specification output difference; skipped pending support.",
    ),
    (
        610,
        "Known GFM specification output difference; skipped pending support.",
    ),
    (
        616,
        "Known GFM specification output difference; skipped pending support.",
    ),
    (
        619,
        "Known GFM specification output difference; skipped pending support.",
    ),
    (
        621,
        "Accepted output difference: Htoo emits an HTTPS URL and includes its scheme in the link text.",
    ),
    (
        622,
        "Known GFM autolink output difference; skipped for follow-up.",
    ),
    (
        623,
        "Known GFM autolink output difference; skipped for follow-up.",
    ),
    (
        624,
        "Known GFM autolink output difference; skipped for follow-up.",
    ),
    (
        625,
        "Known GFM autolink output difference; skipped for follow-up.",
    ),
    (
        626,
        "Known GFM autolink output difference; skipped for follow-up.",
    ),
    (
        627,
        "Known GFM autolink output difference; skipped for follow-up.",
    ),
    (
        628,
        "Known GFM autolink output difference; skipped for follow-up.",
    ),
    (
        629,
        "Known GFM autolink output difference; skipped for follow-up.",
    ),
    (
        630,
        "Known GFM autolink output difference; skipped for follow-up.",
    ),
    (
        631,
        "Known GFM autolink output difference; skipped for follow-up.",
    ),
    (
        652,
        "Known GFM specification output difference; skipped pending support.",
    ),
];
fn skip_reason(example: usize) -> Option<&'static str> {
    SKIPPED_EXAMPLES
        .iter()
        .find_map(|(skipped_example, reason)| (*skipped_example == example).then_some(*reason))
}

fn markdown_cell(value: &str) -> String {
    value
        .replace('|', "&#124;")
        .replace('`', "&#96;")
        .replace('\r', "")
        .replace('\n', "<br>")
}

fn gfm_parser(code: &str) -> String {
    let options = MarkOptions {
        fragment: Some(true),
        heading_ids: Some(false),
        file_name: None,
        gfm: Some(true),
        kramdown: Some(false),
    };
    let mut mark = Mark::new(format!("\n{code}"), Some(options));
    mark.html()
}

fn parse_gfm_spec() -> Vec<GfmSpec> {
    let spec_content = fs::read_to_string("specs/gfm/spec.txt").ok().unwrap();
    let fence = "`".repeat(32);
    let example_header = format!("{fence} example");

    let mut tests = Vec::new();
    let mut state = State::RegularText;

    let mut example_number = 0;
    let mut start_line = 0;
    let mut section = String::new();
    let mut extensions: Vec<String> = Vec::new();
    let mut markdown_lines = String::new();
    let mut html_lines = String::new();

    for (idx, raw_line) in spec_content.lines().enumerate() {
        let line_number = idx + 1;
        let trimmed = raw_line.trim();

        if let Some(rest) = trimmed.strip_prefix(&example_header) {
            state = State::MarkdownExample;
            extensions = rest.split_whitespace().map(String::from).collect();
        } else if trimmed == fence {
            state = State::RegularText;
            example_number += 1;
            let end_line = line_number;

            if !extensions.iter().any(|ext| ext == "disabled") {
                tests.push(GfmSpec {
                    markdown: markdown_lines.replace('→', "\t"),
                    html: html_lines.replace('→', "\t"),
                    example: example_number,
                    start_line,
                    end_line,
                    section: section.clone(),
                    extensions: std::mem::take(&mut extensions),
                });
            }

            start_line = 0;
            markdown_lines.clear();
            html_lines.clear();
        } else if trimmed == "." && matches!(state, State::MarkdownExample) {
            state = State::HtmlOutput;
        } else {
            match state {
                State::MarkdownExample => {
                    if start_line == 0 {
                        start_line = line_number - 1;
                    }
                    markdown_lines.push_str(raw_line);
                    markdown_lines.push('\n');
                }
                State::HtmlOutput => {
                    html_lines.push_str(raw_line);
                    html_lines.push('\n');
                }
                State::RegularText => {
                    if let Some(heading) = raw_line.strip_prefix('#') {
                        let clean_heading = heading.trim_start_matches('#').trim();
                        if !clean_heading.is_empty() {
                            section = clean_heading.to_string();
                        }
                    }
                }
            }
        }
    }

    tests
}

#[test]
fn gfm_passed_json_for_node_js() {
    let passed_specs: Vec<GfmSpec> = parse_gfm_spec()
        .into_iter()
        .filter(|spec| {
            skip_reason(spec.example).is_none() && gfm_parser(&spec.markdown) == spec.html
        })
        .collect();
    let json = serde_json::to_string_pretty(&passed_specs).unwrap();

    fs::write("specs/gfm/passed.json", format!("{json}\n")).unwrap();
}

#[test]
fn gfm_skipped_examples_report() {
    let specs = parse_gfm_spec();
    let mut report = String::from(
        "| Example | Section | Reason | Markdown input | GFM expected HTML | Peisar HTML |\n\
         | ---: | --- | --- | --- | --- | --- |\n",
    );

    for spec in specs {
        let Some(reason) = skip_reason(spec.example) else {
            continue;
        };
        let htoo_html = gfm_parser(&spec.markdown);
        report.push_str(&format!(
            "| {} | {} | {} | `{}` | `{}` | `{}` |\n",
            spec.example,
            markdown_cell(&spec.section),
            markdown_cell(reason),
            markdown_cell(&spec.markdown),
            markdown_cell(&spec.html),
            markdown_cell(&htoo_html),
        ));
    }

    fs::write("peisar-book/src/docs/test_skipped.md", report).unwrap();
}

// ================================================
// 1.
// Basic syntax: Tabs, Backslash escapes, Entity and numeric character references.
// Status : Fixed
// ================================================
#[test]
fn basic_syntax_gfm() {
    let specs = parse_gfm_spec();
    for spec in specs {
        if skip_reason(spec.example).is_some() {
            continue;
        }
        let section = spec.section.clone();
        if section == "Tabs"
            || section == "Backslash escapes"
            || section == "Entity and numeric character references"
        {
            let input = spec.markdown;
            let example = spec.example;
            let expected = gfm_parser(&input);
            let actual = spec.html;
            assert_eq!(expected.clone(), actual.clone());
            println!("Tests passed for gfm spec example {example}")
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
fn simple_blocks_gfm() {
    let specs = parse_gfm_spec();
    for spec in specs {
        if skip_reason(spec.example).is_some() {
            continue;
        }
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
            let expected = gfm_parser(&input);
            let actual = spec.html;
            assert_eq!(expected.clone(), actual.clone());
            println!("Tests passed for gfm spec example {example}")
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
fn block_containers_gfm() {
    let specs = parse_gfm_spec();
    for spec in specs {
        if skip_reason(spec.example).is_some() {
            continue;
        }
        let section = spec.section.clone();
        if section == "Block quotes" || section == "List items" || section == "Lists" {
            let input = spec.markdown;
            let example = spec.example;
            let expected = gfm_parser(&input);
            let actual = spec.html;
            assert_eq!(expected.clone(), actual.clone());
            println!("Tests passed for gfm spec example {example}")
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
fn html_blocks_gfm() {
    let specs = parse_gfm_spec();
    for spec in specs {
        if skip_reason(spec.example).is_some() {
            continue;
        }
        let section = spec.section.clone();
        if section == "HTML blocks" {
            let input = spec.markdown;
            let example = spec.example;
            let expected = gfm_parser(&input);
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
// Status : Need to fixed for [398, 426, 434, 435, 436, 473, 474, 475, 477, 515, 610, 616, 619]
// ==========================================================
#[test]
fn inline_parsing_gfm() {
    let specs = parse_gfm_spec();
    for spec in specs {
        if skip_reason(spec.example).is_some() {
            continue;
        }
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
            let expected = gfm_parser(&input);
            let actual = spec.html;
            assert_eq!(expected.clone(), actual.clone());
            println!("Tests passed for gfm spec example {example}")
        }
    }
}
// Tests for GFM Extensions
#[test]
fn gfm_table_extension() {
    let mut passed_report: Vec<Report> = Vec::new();
    let mut failed_report: Vec<Report> = Vec::new();
    let specs = parse_gfm_spec();
    for spec in specs {
        let section = spec.section.clone();
        let extensions = spec.extensions.clone();
        if section == "Tables (extension)" && extensions.contains(&"table".to_string()) {
            let input = spec.markdown;
            let example = spec.example;
            let expected = gfm_parser(&input);
            let actual = spec.html;
            if skip_reason(example).is_some() {
                continue;
            }
            if expected == actual {
                passed_report.push(Report {
                    input,
                    expected,
                    actual,
                    example,
                });
            } else {
                failed_report.push(Report {
                    input,
                    expected,
                    actual,
                    example,
                });
            }
        }
    }
    // fs::write(
    //     "specs/gfm/passed/table_passed.json",
    //     serde_json::to_string_pretty(&passed_report).unwrap(),
    // )
    // .unwrap();
    // fs::write(
    //     "specs/gfm/failed/table_failed.json",
    //     serde_json::to_string_pretty(&failed_report).unwrap(),
    // )
    // .unwrap();
    assert!(
        failed_report.is_empty(),
        "{} GFM table specification examples failed",
        failed_report.len()
    );
}
#[test]
fn gfm_autolink_extension() {
    let mut passed_report: Vec<Report> = Vec::new();
    let mut failed_report: Vec<Report> = Vec::new();
    let specs = parse_gfm_spec();
    for spec in specs {
        let section = spec.section.clone();
        let extensions = spec.extensions.clone();
        if section == "Autolinks (extension)" && extensions.contains(&"autolink".to_string()) {
            let input = spec.markdown;
            let example = spec.example;
            let expected = gfm_parser(&input);
            let actual = spec.html;
            if skip_reason(example).is_some() {
                continue;
            }
            if expected == actual {
                passed_report.push(Report {
                    input,
                    expected,
                    actual,
                    example,
                });
            } else {
                failed_report.push(Report {
                    input,
                    expected,
                    actual,
                    example,
                });
            }
        }
    }
    assert!(
        failed_report.is_empty(),
        "{} GFM autolink specification examples failed",
        failed_report.len()
    );
}
#[test]
fn gfm_disallowed_raw_html_extension() {
    let mut passed_report: Vec<Report> = Vec::new();
    let mut failed_report: Vec<Report> = Vec::new();
    let specs = parse_gfm_spec();
    for spec in specs {
        let section = spec.section.clone();
        let extensions = spec.extensions.clone();
        if section == "Disallowed Raw HTML (extension)"
            && extensions.contains(&"tagfilter".to_string())
        {
            let input = spec.markdown;
            let example = spec.example;
            let expected = gfm_parser(&input);
            let actual = spec.html;
            if skip_reason(example).is_some() {
                continue;
            }
            if expected == actual {
                passed_report.push(Report {
                    input,
                    expected,
                    actual,
                    example,
                });
            } else {
                failed_report.push(Report {
                    input,
                    expected,
                    actual,
                    example,
                });
            }
        }
    }
    assert!(
        failed_report.is_empty(),
        "{} GFM autolink specification examples failed",
        failed_report.len()
    );
}
