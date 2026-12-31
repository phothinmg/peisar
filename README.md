<!-- markdownlint-disable MD033 -->
<!-- markdownlint-disable MD041 -->
<div align="center">
 <img src="https://peisar.suseejs.org/peisar.svg" width="128" height="128" alt="Peisar" />
  <h1>Peisar</h1>
  <p>A practical Markdown parser engineered in Rust</p>
</div>


[![DOI](https://zenodo.org/badge/github/1366701274.svg)](https://doi.org/10.5281/zenodo.25848504) ![NPM Version](https://img.shields.io/npm/v/peisar?logo=npm&logoColor=%23CB3837)  [![CodeQL](https://github.com/phothinmg/peisar/actions/workflows/github-code-scanning/codeql/badge.svg)](https://github.com/phothinmg/peisar/actions/workflows/github-code-scanning/codeql) 
[![Continuous Releases](https://github.com/phothinmg/peisar/actions/workflows/pkg.yml/badge.svg)](https://github.com/phothinmg/peisar/actions/workflows/pkg.yml) [![Markdown Spec Tests](https://github.com/phothinmg/peisar/actions/workflows/spec.yml/badge.svg)](https://github.com/phothinmg/peisar/actions/workflows/spec.yml)  [![pkg.pr.new](https://pkg.pr.new/badge/phothinmg/peisa)](https://pkg.pr.new/~/phothinmg/peisar)

<!-- ![NPM Downloads](https://img.shields.io/npm/dm/peisar?logo=npm&logoColor=%23CB3837) -->


---

Peisar parses CommonMark Markdown and GitHub Flavored Markdown (GFM) in Rust
and exposes the parser to Node.js through N-API. Its stable API provides
source-spanned ASTs, optional heading IDs, and hooks for parser extensions,
AST visitors, and post-render HTML transforms.

## Features

- CommonMark blocks and inlines, including HTML and reference links
- GFM tables, strikethrough, task lists, and autolinks
- HTML fragments by default; full-document wrappers can be added with
  `renderHtml`
- AST visitors and parser hooks through `document.use()`
- Native Node.js addon, WebAssembly, and Rust library surfaces

## Install

### Node.js

```sh
npm i peisar
```

### Rust

```sh
cargo add peisar
```

## Quick start

### Node.js

```js
const { Mark } = require("peisar");

const document = new Mark("# Hello **world**");

console.log(document.html);
console.log(document.ast);
```

### Rust

```rust
use peisar::{Mark, MarkOptions};

let mut doc = Mark::new(
    "# Hello **world**\n".into(),
    Some(MarkOptions {
        heading_ids: Some(false),
        ..Default::default()
    }),
);
let html = doc.html();

assert_eq!(html, "<h1>Hello <strong>world</strong></h1>\n");
```

### WebAssembly

Build the browser-targeted WebAssembly package with:

```sh
wasm-pack build --release --target web --features wasm
```

Then use the generated package:

```js
import init, { Mark } from "./pkg/peisar.js";

await init();
const document = new Mark("# Hello **world**");
document.use({
  renderHtml([html]) {
    return `<main>${html}</main>`;
  },
});
console.log(document.html);
console.log(document.ast);
```

## Documentation

- [Documentation hub][docs-hub]

### Node.js usage

- [Node.js overview][nodejs-guide]
- [Next.js guide][nodejs-nextjs]
- [Vite guide][nodejs-vite]
- [Node.js API reference][nodejs-api]


### Rust usage

- [Rust overview][rust-guide]
- [Rust API reference][rust-api]

### Benchmarks

- [Benchmark results and methodology][benchmarks]

### Other docs

- [Markdown parsing spec][markdown-spec]
- [docs.rs API documentation][docs]

## Packages

- npm: <https://www.npmjs.com/package/peisar>
- Rust crate: <https://crates.io/crates/peisar>

## Benchmark snapshot

The graph below summarizes the benchmark results documented in
[the benchmark guide](peisar-book/src/docs/benchmarks.md). Each panel uses its
own vertical scale; values are printed above the bars.

![Benchmark results comparing Peisar, marked, markdown-it, and showdown throughput and average peak heap usage across three document sizes](peisar-book/src/docs/benchmark-results.svg) 

Run the benchmark with `npm run benchmark`. Results vary by runtime, hardware,
input, and parser configuration.

## Development

```sh
npm install
npm run spec:test
npm run build
cargo test
```

More detail in [CONTRIBUTING](CONTRIBUTING.md).

## AI integration

Peisar supplies Agent Skills for AI coding tools:

```sh
npx skills add phothinmg/peisar
```

- **peisar-parse-markdown**: consume the Node.js and Rust Markdown APIs
- **peisar-ast-visitors**: make post-parse AST transformations
- **peisar-parser-hooks**: add syntax recognized during parsing
- **peisar-development**: modify and validate the codebase

## License

[Apache-2.0][license] © [Pho Thin Maung][ptm]

Security policy: [SECURITY.md](SECURITY.md)

<!-- Links and Badges -->

[license]: LICENSE
[ptm]: https://github.com/phothinmg
[docs]: https://docs.rs/peisar "Documentation"
[docs_img]: https://docs.rs/peisar/badge.svg "Documentation"
[docs-hub]: https://github.com/phothinmg/peisar/blob/main/peisar-book/src/docs/README.md
[nodejs-guide]: https://github.com/phothinmg/peisar/blob/main/peisar-book/src/docs/nodejs/README.md
[nodejs-nextjs]: https://github.com/phothinmg/peisar/blob/main/peisar-book/src/docs/nodejs/nextjs.md
[nodejs-vite]: https://github.com/phothinmg/peisar/blob/main/peisar-book/src/docs/nodejs/vite.md
[nodejs-api]: https://github.com/phothinmg/peisar/blob/main/peisar-book/src/docs/nodejs/apis.md
[browser-example]: https://github.com/phothinmg/peisar/tree/main/examples/browser
[rust-guide]: https://github.com/phothinmg/peisar/blob/main/peisar-book/src/docs/rust/README.md
[rust-api]: https://github.com/phothinmg/peisar/blob/main/peisar-book/src/docs/rust/apis.md
[benchmarks]: https://github.com/phothinmg/peisar/blob/main/peisar-book/src/docs/benchmarks.md
[markdown-spec]: https://github.com/phothinmg/peisar/blob/main/peisar-book/src/docs/markdown-spec.md
