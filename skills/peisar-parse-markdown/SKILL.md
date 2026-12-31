---
name: peisar-parse-markdown
description: Parse Markdown and render HTML with Peisar's Node.js, Rust, or WebAssembly API. Use for HTML fragments, AST access, parser options, and plugin hooks.
---

# Parse Markdown with Peisar

Peisar parses CommonMark and GitHub Flavored Markdown (GFM), exposes
source-spanned ASTs, and renders HTML fragments. It does not extract
frontmatter or support Kramdown attributes. The default options enable GFM
and generated heading IDs.

## Node.js

```js
import { Mark } from "peisar";

const document = new Mark("# Hello **world**");
console.log(document.html);
console.log(document.ast);
```

`Mark` accepts optional `gfm`, `headingIds`, and `fileName` options. Use
`document.use(plugin)` to register parsing hooks, AST visitors, or a
post-render `renderHtml` hook. The HTML renderer always returns a fragment;
use `renderHtml` to add a full-document wrapper.

## Rust

Add the crate with `cargo add peisar`.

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

`MarkOptions` contains `gfm`, `heading_ids`, and `file_name`. The lower-level
`peisar::ast` and `peisar::render` modules provide direct AST parsing and
rendering APIs; `peisar::plugin` contains parser and visitor hooks.

See the [Node.js API reference](../../peisar-book/src/docs/nodejs/apis.md)
and [Rust API reference](../../peisar-book/src/docs/rust/apis.md) for details.

## WebAssembly

The npm package exposes the browser-targeted WebAssembly API through
`peisar/wasm`. Initialize it before creating a `Mark` instance:

```js
import init, { Mark } from "peisar/wasm";

await init();
const document = new Mark("# Hello **world**");
console.log(document.html);
```

The WebAssembly entry point is separate from the native Node.js API. To build
it from source, use `wasm-pack build --release --target web --features wasm`.
For Vite Markdown imports as React components, see the
[`vite-plugin-peisar` guide](../../peisar-book/src/docs/nodejs/vite.md).
