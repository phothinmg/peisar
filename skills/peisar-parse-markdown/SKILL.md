---
name: peisar-parse-markdown
description: Parse Markdown and render HTML with Peisar's native Node.js addon or Rust library. Use for HTML rendering, AST access, raw YAML/TOML/JSON frontmatter, and parser options.
---

# Parse Markdown with Peisar

Peisar supports CommonMark, GFM, Kramdown block attributes, YAML/TOML/JSON
frontmatter extraction, source spans, and HTML rendering. Frontmatter is
returned as raw text; Peisar does not deserialize it.

## Node.js

```js
const { peisar } = require("peisar");

const document = new peisar.Peisar("# Hello **world**", { fragment: true });
console.log(document.html);
console.log(document.ast);
console.log(document.frontmatter);
```

`Peisar` accepts optional GFM, Kramdown, file-name, and rendering options.
Set `headingIds: true` to generate slug IDs for headings during HTML
rendering. Explicit heading IDs are preserved, repeated generated slugs get
numeric suffixes, and the parsed AST is unchanged. Use `document.use(plugin)`
to register parser hooks or AST visitors.

`document.frontmatter` contains `frontmatterType` (`"Yaml"`, `"Toml"`,
`"Json"`, or `"Empty"`) and the raw frontmatter text in `raw`. It is not
deserialized. For standalone data, the package also exports
`toml.parseToml` / `toml.parseTomlAsync` and `yaml.yamlParser` / `yaml.loadYaml`.

## Rust

The high-level wrapper and options are available from the crate root:

```rust
use peisar::{Peisar, PeisarOptions};

let mut document = Peisar::new(
    "# Hello\n".into(),
    Some(PeisarOptions {
        fragment: Some(true),
        heading_ids: Some(true),
        ..Default::default()
    }),
);
assert_eq!(document.html(), "<h1 id=\"hello\">Hello</h1>\n");
```

Set `heading_ids: Some(true)` to generate heading slug IDs only in the rendered
HTML. Explicit heading IDs are preserved; generated duplicates receive
numeric suffixes. This does not modify the AST.

The lower-level Rust APIs are available without Cargo features:

- `peisar::ast` for AST types and parser helpers
- `peisar::render` for HTML rendering
- `peisar::plugin` for plugin types, callbacks, and parser hooks
- `peisar::yaml` for YAML parsing and file loading
- `peisar::toml` for the TOML parser

`Peisar::frontmatter()` returns a `Frontmatter` value with a format enum and
raw content. The `npm` Cargo feature is only needed when building the Node.js
bindings.

See the [Rust API reference](../../peisar-book/src/docs/rust/apis.md) and
[Node.js API reference](../../peisar-book/src/docs/nodejs/apis.md) for details.
