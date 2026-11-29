# Node.js usage

Peisar's main Node.js package is the native addon published as `peisar`.
Use it in Node.js servers, scripts, build tools, and frameworks that can load
native `.node` binaries.

This page is the Node.js overview. Use it as the entry point for framework,
runtime, and API-specific guides.

## At a glance

- Package: `peisar`
- Module surface: named `peisar`, `toml`, and `yaml` namespaces from
  `require("peisar")` or `import ... from "peisar"`
- Runtime requirement: see the `engines.node` field in the root
  [package.json](https://github.com/phothinmg/peisar/blob/main/package.json)
- Browser and WASI runtimes: see [WASM](./wasm.md)
- Full API details: see [Node.js API reference](./apis.md)

For browser-only runtimes or environments that cannot load native addons, use
the WebAssembly package documented in [WASM](./wasm.md).

## Install

```sh
npm i peisar
```

## Basic usage

```js
const { peisar } = require("peisar");

const document = new peisar.Peisar(
  `---
title: Hello
---

# Hello **world**`,
  { fragment: true },
);

console.log(document.html);
console.log(document.frontmatter);
```

## Current API structure

The Node.js API in the `peisar` namespace currently centers around these
classes and properties:

| Export | Purpose |
| --- | --- |
| `peisar.Peisar` | Parse one Markdown document and read `ast`, `html`, or `frontmatter` |
| `peisar.PeisarAst` | Parse a document and read its AST or frontmatter without rendering |
| `toml.parseToml`, `toml.parseTomlAsync` | Parse TOML synchronously or asynchronously |
| `yaml.yamlParser`, `yaml.loadYaml` | Parse YAML text or load a YAML file |

The classes and API types are under the `peisar` namespace. Frontmatter is
returned as `{ frontmatterType, raw }`. The type is `"Yaml"`,
`"Toml"`, `"Json"`, or `"Empty"`; Peisar does not deserialize the raw content.
See the [API reference](./apis.md) for the formats and shape.

Detailed signatures and option shapes are in the
[Node.js API reference](./apis.md).

## Preferred extension API

Use `document.use()` for Node.js integrations. A plugin may provide any
combination of:

- `visitBlock`
- `visitInline`
- `parseBlock`
- `parseInline`

```js
const { peisar } = require("peisar");

const document = new peisar.Peisar("# Hello", { fragment: true });

document.use({
  visitBlock([block]) {
    if (block.type === "Heading") {
      return { recurse: true };
    }
  },
});
```

## Related guides

- [Next.js](./nextjs.md)
- [Vite](./vite.md)
- [WASM environments](./wasm.md)
- [Node.js API reference](./apis.md)
- [Documentation hub](../README.md)
