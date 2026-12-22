# Rust usage

Peisar's Markdown parser and HTML renderer are implemented in Rust. The Rust
crate is no longer published to crates.io after version 2.2.0; this guide
describes the source API.

## Parse and render

```rust
use peisar::{Mark, MarkOptions};

let mut document = Mark::new(
    "# Hello **world**".into(),
    Some(MarkOptions {
        heading_ids: Some(false),
        ..Default::default()
    }),
);
assert_eq!(document.html(), "<h1>Hello <strong>world</strong></h1>\n");
```

The renderer always returns an HTML fragment. `MarkOptions` configures GFM,
heading IDs, and optional file-name metadata.

## AST and plugins

Use `peisar::ast` to work with `MarkDocument`, `Block`, and `Inline`.
`md_to_ast_with_hooks` accepts a `ParserHooks` registry for custom syntax;
`visit_document_mut` applies a `PluginFactory` visitor to an AST. After
rendering with `ast_to_html`, a plugin's `render_html` method can wrap or
transform the HTML string.

See the [Rust API reference](./apis.md) for the module details and
[Node.js API reference](../nodejs/apis.md) for the JavaScript plugin object.
