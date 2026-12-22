---
name: peisar-development
description: Build, test, and modify Peisar's Rust Markdown parser, HTML renderer, plugin hooks, and Node.js N-API bindings.
---

# Peisar Development

Peisar is a CommonMark/GFM parser and HTML renderer implemented in Rust and
exposed to Node.js through N-API. Its public extension stages are parser
hooks, AST visitors, and post-render HTML hooks. Frontmatter extraction and
Kramdown attributes are not part of the current API.

## Layout

```text
src/
├── lib.rs             Node.js Mark wrapper and crate entry points
├── options.rs         MarkOptions
├── ast/               AST types and Markdown-to-AST parsing
├── parsers/           Block, inline, and GFM table parsers
├── plugin.rs          Parser hooks, AST visitors, and HTML transforms
└── render/            AST-to-HTML rendering and render cache
```

The generated TypeScript declarations are produced by the N-API build; do
not hand-edit them.

## Build and test

```sh
npm install
npm run spec:test
npm run build
cargo test
```

`npm run spec:test` runs the CommonMark/GFM specification tests.
`npm run build` builds the Node.js addon and package loaders.
`cargo test` runs Rust unit and integration tests.

## Change guidelines

- Keep parsing, visitors, and rendering behavior in their corresponding
  `src/ast`, `src/parsers`, `src/plugin.rs`, and `src/render` modules.
- `MarkOptions` currently exposes `gfm`, `headingIds`/`heading_ids`, and
  `fileName`/`file_name`.
- Built-in rendering always returns an HTML fragment. Use the `renderHtml`
  plugin hook for wrappers or host-provided sanitization.
- Use `document.use()` for Node.js plugin integrations. Parser callbacks run
  before built-in parsing, visitors run on the AST, and `renderHtml` runs
  after rendering.
