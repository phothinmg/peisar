# Node.js usage

Peisar provides a native Node.js addon backed by its Rust Markdown parser.
Use it in Node.js applications, scripts, build tools, and server-side
framework integrations.

## Install

```sh
npm install peisar
```

## Basic usage

```js
import { Mark } from "peisar";

const document = new Mark("# Hello **world**");
console.log(document.html);
console.log(document.ast);
```

The renderer returns an HTML fragment and generates heading IDs by default.
Options are `gfm`, `headingIds`, and `fileName`; see the
[API reference](./apis.md) for their defaults and details.

## Plugin hooks

Register a plugin using `document.use(plugin)`. Plugins can extend parsing,
transform the AST, and transform final HTML through the hooks `parseBlock`,
`parseInline`, `visitBlock`, `visitInline`, and `renderHtml`.

The `renderHtml` hook runs after built-in rendering and visitor callbacks.
Use it to add a full-document wrapper or pass the output to an explicitly
chosen HTML sanitizer. Peisar does not sanitize HTML automatically.

See [Creating Peisar plugins](../../plugins/README.md) for examples covering
all five hooks.

See the [parser hooks skill](../../../../skills/peisar-parser-hooks/SKILL.md),
[AST visitors skill](../../../../skills/peisar-ast-visitors/SKILL.md), and
[API reference](./apis.md) for callback shapes and examples.

## Framework integrations

See [Next.js](./nextjs.md) and [Vite](./vite.md) for integration guidance.
