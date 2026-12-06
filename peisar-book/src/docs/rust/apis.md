# Rust API reference

The crate exposes `Peisar`, `PeisarOptions`, and frontmatter types at its root.
The public `ast`, `render`, `plugin`, `toml`, and `yaml` modules are available
without Cargo features. The `npm` feature enables the Node.js N-API bindings.

## High-level parser

`Peisar` parses and renders one Markdown document. Its `ast()`, `html()`, and
`frontmatter()` methods return the parsed AST, rendered HTML, and extracted
frontmatter. Use `use_plugin()` to register visitors or parser hooks.

```rust
use peisar::{Peisar, PeisarOptions};

let mut document = Peisar::new(
    "# Hello".into(),
    Some(PeisarOptions {
        fragment: Some(true),
        ..Default::default()
    }),
);
assert_eq!(document.html(), "<h1>Hello</h1>\n");
```

`PeisarOptions` configures GFM and Kramdown parsing, optional file metadata,
and HTML output. Set `heading_ids: Some(true)` to generate slug IDs for `h1`
through `h6`; explicit heading IDs are preserved. Its default enables GFM and
Kramdown and renders a complete HTML document without generated heading IDs.
`Frontmatter` contains `frontmatter_type` and `raw`; its contents are not
deserialized.

## `peisar::ast`

`PeisarAst` parses Markdown with frontmatter extraction and supports plugins,
but does not render HTML. `AstOptions` configures GFM, Kramdown, and the
optional file name.

```rust
use peisar::ast::PeisarAst;

let mut document = PeisarAst::new("# Hello\n".into(), None);
assert_eq!(document.get_ast().children.len(), 1);
```

For direct parsing without frontmatter extraction, use `md_to_ast` and the
types under `peisar::ast::tokens`:

```rust
use peisar::ast::{AstOptions, md_to_ast};
use peisar::ast::tokens::PeisarDocument;

let document: PeisarDocument = md_to_ast("# Hello", &AstOptions::default(), None);
assert_eq!(document.children.len(), 1);
```

`peisar::ast::tokens` also exports `Block`, `Inline`, and supporting AST
types. Source-position types `Position` and `Span` are in
`peisar::ast::span`.

## `peisar::render`

Use `ast_to_html` to render a `PeisarDocument` directly, or use `AstToHtml`
for incremental rendering. `RenderOptions` configures fragment mode and
full-document metadata.

## `peisar::plugin`

`PeisarPlugin` combines optional visitor callbacks (`visit_block`,
`visit_inline`) and parser hooks (`parse_block`, `parse_inline`). Register a
plugin with `Peisar::use_plugin()` or `PeisarAst::add_plugin()`. The plugin
module exports the callback contexts, control/result types, `ParserHooks`,
and `PluginFactory`.

```rust
use peisar::ast::tokens::Block;
use peisar::plugin::{PeisarPlugin, VisitorControl};
use peisar::Peisar;

let mut document = Peisar::new("# Hello\n".into(), None);
document.use_plugin(PeisarPlugin {
    visit_block: Some(Box::new(|mut block| {
        if let Block::Heading { level, .. } = &mut block {
            *level = (*level + 1).min(6);
        }
        Some(VisitorControl {
            recurse: Some(true),
            ..Default::default()
        })
    })),
    ..Default::default()
});
assert!(document.html().contains("<h2>Hello</h2>"));
```

See the [Rust plugin example](https://github.com/phothinmg/peisar/blob/main/examples/rust/plugin.rs)
for visitor and parser-hook examples.

## TOML and YAML

The `peisar::yaml` module provides `yaml_parser`, which returns a
`serde_json::Value`, and `load_yaml`, which reads a file and deserializes it
into a caller-provided type implementing Serde's `DeserializeOwned`.

The `peisar::toml` module exposes the low-level `TomlParser`. The JavaScript
`parseToml` and `parseTomlAsync` functions are N-API bindings enabled by the
`npm` feature.

## Cargo features

No Cargo features are required for Rust APIs:

```toml
[dependencies]
peisar = "2.2.0"
```

Enable the `npm` feature only when building the Node.js bindings.
