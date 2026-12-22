# Quick Start

Peisar parses a Markdown string and exposes its abstract syntax tree (AST)
and rendered HTML. Choose the [Node.js](#nodejs) or
[Rust](#rust) example to get started.

## Node.js

Install the package:

```sh
npm install peisar
```

Parse and render a Markdown document:

```js
import { Mark } from "peisar";

const document = new Mark("# Hello **world**");

console.log(document.html);
// <h1>Hello <strong>world</strong></h1>
console.log(document.ast);
```

Peisar always returns an HTML fragment. Use `renderHtml` in a plugin to add
a document wrapper or transform the output. See the
[Node.js overview](docs/nodejs/README.md) for plugin examples.

## Rust

Add Peisar to your `Cargo.toml`:

```toml
[dependencies]
peisar = "2.2.0"
```

Then parse and render Markdown:

```rust
use peisar::{Mark, MarkOptions};

let mut document = Mark::new(
    "# Hello **world**\n".into(),
    Some(MarkOptions {
        heading_ids: Some(false),
        ..Default::default()
    }),
);

println!("{}", document.html());
```

See the [Rust overview](docs/rust/README.md) for lower-level AST access and
plugin hooks.

## Next steps

- [Node.js guides](docs/nodejs/README.md)
- [Rust guides](docs/rust/README.md)
- [Markdown language specification](docs/markdown-spec.md)
