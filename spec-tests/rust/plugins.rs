use peisar::ast::span::Span;
use peisar::ast::tokens::{Block, Inline};
use peisar::plugin::{
    BlockParseResult, InlineParseResult, InlineVisitorControl, PeisarPlugin, VisitorControl,
};
use peisar::{Peisar, PeisarOptions};

fn parser() -> Peisar {
    Peisar::new(
        "# title\n\n[[inline]]\n\n@@block\n".to_string(),
        Some(PeisarOptions {
            fragment: Some(true),
            ..Default::default()
        }),
    )
}

#[test]
fn inline_visitor_recurses_without_a_block_visitor() {
    let mut document = Peisar::new(
        "# hello\n\nparagraph\n".to_string(),
        Some(PeisarOptions {
            fragment: Some(true),
            ..Default::default()
        }),
    );
    document.use_plugin(PeisarPlugin {
        visit_inline: Some(Box::new(|inline: Inline| {
            if let Inline::Text { value, .. } = inline {
                Some(InlineVisitorControl {
                    insert_after: Some(vec![Inline::Text {
                        value: value.to_uppercase(),
                        pos: Span::default(),
                    }]),
                    ..Default::default()
                })
            } else {
                None
            }
        })),
        ..Default::default()
    });

    let ast = document.ast();
    assert!(matches!(
        &ast.children[0],
        Block::Heading { children, .. }
            if matches!(children.as_slice(), [Inline::Text { value: first, .. }, Inline::Text { value: second, .. }] if first == "hello" && second == "HELLO")
    ));
    assert!(matches!(
        &ast.children[1],
        Block::Paragraph { children, .. }
            if matches!(children.as_slice(), [Inline::Text { value: first, .. }, Inline::Text { value: second, .. }] if first == "paragraph" && second == "PARAGRAPH")
    ));
}

#[test]
fn unified_plugin_runs_all_four_callbacks() {
    let mut document = parser();
    document.use_plugin(PeisarPlugin {
        visit_block: Some(Box::new(|block: Block| {
            Some(if matches!(block, Block::Heading { .. }) {
                VisitorControl {
                    insert_after: Some(vec![Block::ThematicBreak {
                        pos: Span::default(),
                    }]),
                    recurse: Some(true),
                    ..Default::default()
                }
            } else {
                VisitorControl {
                    recurse: Some(true),
                    ..Default::default()
                }
            })
        })),
        visit_inline: Some(Box::new(|inline: Inline| {
            if let Inline::Text { value, .. } = inline {
                Some(InlineVisitorControl {
                    insert_after: Some(vec![Inline::Text {
                        value: value.to_uppercase(),
                        pos: Span::default(),
                    }]),
                    ..Default::default()
                })
            } else {
                None
            }
        })),
        parse_block: Some(Box::new(|ctx| {
            (ctx.line == "@@block").then(|| BlockParseResult {
                block: Some(Block::ThematicBreak {
                    pos: Span::default(),
                }),
                consumed: Some(1),
            })
        })),
        parse_inline: Some(Box::new(|ctx| {
            ctx.rest
                .starts_with("[[inline]]")
                .then(|| InlineParseResult {
                    inline: Some(Inline::Text {
                        value: "hooked".to_string(),
                        pos: Span::default(),
                    }),
                    consumed: Some(10),
                })
        })),
    });

    let ast = document.ast();
    assert!(matches!(
        &ast.children[0],
        Block::Heading {
            children,
            ..
        } if matches!(children.as_slice(), [Inline::Text { value: first, .. }, Inline::Text { value: second, .. }] if first == "title" && second == "TITLE")
    ));
    assert!(matches!(ast.children[1], Block::ThematicBreak { .. }));
    assert!(matches!(
        &ast.children[2],
        Block::Paragraph { children, .. }
            if matches!(children.as_slice(), [Inline::Text { value: first, .. }, Inline::Text { value: second, .. }] if first == "hooked" && second == "HOOKED")
    ));
    assert!(matches!(ast.children[3], Block::ThematicBreak { .. }));
}
