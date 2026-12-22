# Rust API reference

The crate provides `Mark`, `MarkOptions`, AST parsing and rendering helpers,
and plugin traits. The Rust crate is no longer published to crates.io after
version 2.2.0.

## Parse and render

```rust
use peisar::{Mark, MarkOptions};

let mut document = Mark::new(
    "# Hello".into(),
    Some(MarkOptions {
        heading_ids: Some(false),
        ..Default::default()
    }),
);
assert_eq!(document.html(), "<h1>Hello</h1>\n");
```

`MarkOptions` contains optional `file_name`, `heading_ids`, and `gfm` fields.
The default enables GFM and generated heading IDs. The renderer always emits
an HTML fragment; full-document wrappers can be implemented with a
post-render HTML hook.

## `peisar::ast`

`MarkDocument::parse` and `md_to_ast` parse Markdown into an AST.
`md_to_ast_with_hooks` additionally accepts a `ParserHooks` registry. AST node
types, including `Block`, `Inline`, `MarkDocument`, and `ListItem`, are
available from `peisar::ast`. Source positions are represented by `Position`
and `Span` in `peisar::ast::span`.

```rust
use peisar::{MarkOptions, ast::MarkDocument};

let document = MarkDocument::parse(
    "# Hello",
    &MarkOptions::default(),
    Some("guide.md".into()),
);
assert_eq!(document.children.len(), 1);
```

## `peisar::render`

Use `ast_to_html` to render a `MarkDocument`, or use `AstToHtml` for
incremental rendering. Rendering always produces an HTML fragment.

## `peisar::plugin`

`PluginFactory` defines the four parser and visitor hooks:
`try_parse_block`, `try_parse_inline`, `visit_block`, and `visit_inline`.
`render_html` is the fifth hook and transforms the rendered HTML after
AST-to-HTML rendering. HTML transformations can also be applied directly
after calling `ast_to_html`.

`ParserHooks` stores parser-hook implementations in registration order.
`visit_document_mut` runs a visitor against a document AST. Parser hooks
consume source lines/characters, while visitor controls can remove, replace,
insert, or recursively visit nodes.

The JavaScript N-API integration uses `Mark::use()` with a JavaScript plugin
object; Rust consumers may implement `PluginFactory` for parser/visitor
behavior and invoke `render_html` on the resulting HTML.

See the [Node.js API reference](../nodejs/apis.md) for the plugin object
shape and [development skill](../../../../skills/peisar-development/SKILL.md)
for build and test commands.
