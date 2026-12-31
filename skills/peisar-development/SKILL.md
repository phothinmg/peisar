---
name: peisar-development
description: Build, test, and modify Peisar's Rust Markdown parser, HTML renderer, plugin hooks, Node.js N-API bindings, and WebAssembly target.
---

# Peisar Development

Peisar is a CommonMark/GFM parser and HTML renderer implemented in Rust and
exposed to Node.js through N-API and to browsers through WebAssembly. Its
public extension stages are parser hooks, AST visitors, and post-render HTML
hooks. Frontmatter extraction and Kramdown attributes are not part of the
current API.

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
npm run test -- spec
npm run test -- api
cargo test
```

The `spec` test target builds the Node.js and WebAssembly packages, then runs
CommonMark/GFM tests across Rust, Node.js, and WebAssembly. The `api` target
tests the Rust, Node.js, and WebAssembly APIs. `cargo test` runs Rust unit and
integration tests. To build the browser-targeted package directly, use:

```sh
wasm-pack build --release --target web --features wasm
```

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
