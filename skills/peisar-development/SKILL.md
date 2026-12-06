---
name: peisar-development
description: Build, test, and modify Peisar's Rust implementation and native Node.js bindings. Use when changing Markdown parsing, HTML rendering, front matter, YAML handling, or N-API surfaces.
---

# Peisar Development

Peisar provides a Rust Markdown parser, renderer, frontmatter extractor,
plugin API, and optional Node.js N-API bindings.

## Layout

```text
src/
├── lib.rs                             public modules and root re-exports
├── peisar_core/
│   ├── config.rs                      parser and rendering options
│   ├── control.rs                     plugin callbacks and controls
│   ├── frontmatter/                   frontmatter extraction and types
│   ├── html.rs                        HTML rendering
│   ├── options.rs                     AST parsing options
│   ├── parsers/                       block, inline, and plugin parsers
│   └── tokens/                        AST nodes and source spans
├── toml/                              TOML parsing
└── yaml/                              YAML parsing helpers
```

`Peisar` and `PeisarOptions` are re-exported at the crate root. The Rust
`ast`, `render`, `plugin`, `toml`, and `yaml` modules require no Cargo
features. The `npm` feature enables N-API bindings; the Node.js package
exports `peisar`, `toml`, and `yaml` namespaces. The `peisar` namespace
contains `Peisar` (`ast`, `html`, and `frontmatter` getters, `use()`, and
`setHtmlCacheEnabled()`), `PeisarAst`, and the related types. The generated
TypeScript declarations are output by the N-API build; do not hand-edit them.

## Build and test

```sh
npm install
npm run spec:test
npm run build
cargo test
```

`npm run spec:test` runs the Rust and Node.js specification tests.
`npm run build` produces the package loaders and TypeScript declarations.
Use `cargo test` for Rust unit and integration tests.

Do not hand-edit the generated `index.d.ts`; the type unions in the
declaration file are generated as part of the N-API build.

## Change guidelines

- AST and plugin implementation changes belong in `src/peisar_core/`; update
  the crate's public modules or N-API wrapper when its integration surface
  changes.
- Heading IDs are an opt-in HTML-rendering option (`heading_ids` in Rust,
  `headingIds` in Node.js); generated IDs do not modify the parsed AST.
- Prefer `document.use()` for Node.js plugin integrations.
- napi numerics: config fields crossing the boundary use `i64`/`u32` (not
  `u64`/`usize`); clamp in the resolved accessors.
- Rust consumers use `peisar::ast` and `peisar::plugin` without feature
  flags. Use `Peisar` from the crate root for HTML rendering and front matter.
