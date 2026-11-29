<!-- markdownlint-disable MD033 -->
<!-- markdownlint-disable MD041 -->
<div align="center">
 <img src="peisar.svg" width="128" height="128" alt="Peisar palm-leaf manuscript logo" />
  <h1>Peisar</h1>
  <p>A practical Markdown parser engineered in Rust</p>
</div>


![NPM Version](https://img.shields.io/npm/v/peisar?logo=npm&logoColor=%23CB3837) ![Crates.io Version](https://img.shields.io/crates/v/peisar?logo=rust) [![Documentation][docs_img]][docs] [![CodeQL](https://github.com/phothinmg/peisar/actions/workflows/github-code-scanning/codeql/badge.svg)](https://github.com/phothinmg/peisar/actions/workflows/github-code-scanning/codeql) 
[![Continuous Releases](https://github.com/phothinmg/peisar/actions/workflows/pkg.yml/badge.svg)](https://github.com/phothinmg/peisar/actions/workflows/pkg.yml) [![Markdown Spec Tests](https://github.com/phothinmg/peisar/actions/workflows/spec.yml/badge.svg)](https://github.com/phothinmg/peisar/actions/workflows/spec.yml) ![NPM Downloads](https://img.shields.io/npm/dm/peisar?style=flat-square) [![pkg.pr.new](https://pkg.pr.new/badge/phothinmg/peisa)](https://pkg.pr.new/~/phothinmg/peisa)

<!-- ![NPM Downloads](https://img.shields.io/npm/dm/peisar?logo=npm&logoColor=%23CB3837) -->


---

Peisar parses CommonMark Markdown with GitHub Flavored Markdown (GFM),
Kramdown block attributes, YAML/TOML/JSON frontmatter extraction, source
spans, AST visitors, custom parser hooks, and a Rust-first architecture that
is also exposed to Node.js through N-API.

## Features

- CommonMark blocks and inlines, including HTML and reference links
- GFM tables, strikethrough, task lists, and autolinks
- Kramdown block attributes such as `{:#intro .lead key="value"}`
- YAML, TOML, and JSON frontmatter extraction (raw content, not deserialized)
- AST visitors and parser hooks through `document.use()`
- Native Node.js addon and Rust library surfaces

## Install

### Node.js

```sh
npm i peisar
```

### Rust

```toml
[dependencies]
peisar = "2.1.13"
```

## Quick start

### Node.js

```js
const { peisar } = require("peisar");

const document = new peisar.Peisar("# Hello **world**", { fragment: true });

console.log(document.html);
console.log(document.ast);
console.log(document.frontmatter);
```

### Rust

```rust
use peisar::{Peisar, PeisarOptions};

let mut doc = Peisar::new(
    "# Hello **world**\n".into(),
    Some(PeisarOptions {
        fragment: Some(true),
        ..Default::default()
    }),
);
let html = doc.html();

assert_eq!(html, "<h1>Hello <strong>world</strong></h1>\n");
```

## Documentation

- [Documentation hub][docs-hub]

### Node.js usage

- [Node.js overview][nodejs-guide]
- [Next.js guide][nodejs-nextjs]
- [Vite guide][nodejs-vite]
- [WASM guide][nodejs-wasm]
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
- crates.io: <https://crates.io/crates/peisar>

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
[nodejs-wasm]: https://github.com/phothinmg/peisar/blob/main/peisar-book/src/docs/nodejs/wasm.md
[nodejs-api]: https://github.com/phothinmg/peisar/blob/main/peisar-book/src/docs/nodejs/apis.md
[browser-example]: https://github.com/phothinmg/peisar/tree/main/examples/browser
[rust-guide]: https://github.com/phothinmg/peisar/blob/main/peisar-book/src/docs/rust/README.md
[rust-api]: https://github.com/phothinmg/peisar/blob/main/peisar-book/src/docs/rust/apis.md
[benchmarks]: https://github.com/phothinmg/peisar/blob/main/peisar-book/src/docs/benchmarks.md
[markdown-spec]: https://github.com/phothinmg/peisar/blob/main/peisar-book/src/docs/markdown-spec.md
