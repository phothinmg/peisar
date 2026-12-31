use peisar::{
    Mark,
    ast::{Block, Inline, span::Span},
    plugin::{
        BlockParseResult, InlineParseResult, InlineVisitorControl, MarkPlugin, VisitorControl,
    },
};

fn text(value: &str) -> Inline {
    Inline::Text {
        value: value.to_string(),
        pos: Span::default(),
    }
}

#[test]
fn rust_plugin_hooks_parse_visit_and_render() {
    let plugin = MarkPlugin {
        parse_block: Some(Box::new(|ctx| {
            ctx.line.strip_prefix("plugin:")?;
            Some(BlockParseResult {
                block: Some(Block::Paragraph {
                    children: vec![text("custom")],
                    pos: Span::default(),
                    attrs: None,
                }),
                consumed: Some(1),
            })
        })),
        parse_inline: Some(Box::new(|ctx| {
            let code = ctx.rest.strip_prefix('@')?;
            let end = code
                .find(|ch: char| !ch.is_ascii_alphanumeric())
                .unwrap_or(code.len());
            (end > 0).then(|| InlineParseResult {
                inline: Some(Inline::Code {
                    code: code[..end].to_string(),
                    pos: Span::default(),
                }),
                consumed: Some((end + 1) as u32),
            })
        })),
        visit_block: Some(Box::new(|_| {
            Some(VisitorControl {
                recurse: Some(true),
                ..VisitorControl::default()
            })
        })),
        visit_inline: Some(Box::new(|inline| match inline {
            Inline::Text { value, .. } if value == "custom" => Some(InlineVisitorControl {
                replace_with: Some(vec![text("CUSTOM")]),
                ..InlineVisitorControl::default()
            }),
            _ => None,
        })),
        render_html: Some(Box::new(|html| Some(format!("<main>{html}</main>")))),
    };

    let mut markdown = Mark::new("plugin:hello\n\nordinary @code".to_string(), None);
    markdown.use_plugin(plugin);

    assert_eq!(
        markdown.html(),
        "<main><p>CUSTOM</p>\n<p>ordinary <code>code</code></p>\n</main>"
    );
}

#[test]
fn rust_render_hook_can_decline_to_transform_html() {
    let plugin = MarkPlugin {
        render_html: Some(Box::new(|_| None)),
        ..MarkPlugin::default()
    };
    let mut markdown = Mark::new("hello".to_string(), None);
    markdown.use_plugin(plugin);

    assert_eq!(markdown.html(), "<p>hello</p>\n");
}
