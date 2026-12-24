---
name: peisar-parser-hooks
description: Extend Peisar with custom block or inline syntax during parsing in Node.js or Rust, or transform rendered HTML with a post-render hook.
---

# Peisar Plugin Hooks

Peisar has three sequential plugin stages:

1. `parseBlock` and `parseInline` run before the built-in parsers. Use them
   for new syntax such as directives, wikilinks, or mentions.
2. `visitBlock` and `visitInline` transform the parsed AST.
3. `renderHtml` transforms the HTML string after the built-in renderer.

Parser hooks run in registration order; the first result for a position wins.
Return `undefined` in JavaScript or `None` in Rust to decline.

## Node.js

Register a plain plugin object using `document.use()`. Each callback receives
a one-item tuple.

```js
import { Mark } from "peisar";

const document = new Mark("See [[Some Page]].");
const zero = { line: 0, column: 0, offset: 0 };

document.use({
  parseInline([{ rest }]) {
    if (!rest.startsWith("[[")) return;
    const close = rest.indexOf("]]");
    if (close === -1) return;
    const target = rest.slice(2, close);
    return {
      inline: {
        type: "Link",
        text: [
          { type: "Text", value: target, pos: { start: zero, end: zero } },
        ],
        url: `/wiki/${target.replaceAll(" ", "_")}`,
        title: null,
        autolink: false,
        pos: { start: zero, end: zero },
      },
      consumed: close + 2,
    };
  },
  renderHtml([html]) {
    return `<!doctype html><html><body>${html}</body></html>`;
  },
});

console.log(document.html);
```

`parseBlock([{ line, lineIndex, lines }])` returns `{ block, consumed }`.
`parseInline([{ rest, index }])` returns `{ inline, consumed }`. Block
consumption counts lines and must be at least one; inline consumption counts
characters from the start of `rest` and must be positive. Returning no result
declines the position.

Hook-produced nodes must have a complete `pos` object. Peisar replaces the
returned node's root span with the span calculated from `consumed`. Avoid
over-consuming: the count includes all consumed characters, including
delimiters.

Register parser hooks before depending on `ast` or `html`; registering a
parser hook reparses the original source. Visitors run on the parsed AST
before rendering. `renderHtml` hooks run after rendering, in plugin
registration order, receiving the previous hook's output. Returning
`undefined` leaves that output unchanged.

Use `renderHtml` for wrappers or to integrate an HTML sanitizer. Peisar does
not sanitize raw HTML automatically.

## Rust

Add the crate with `cargo add peisar`.

Implement `peisar::plugin::PluginFactory` for block/inline parser callbacks,
AST visitors, or an HTML transform. Pass parser hooks to
`peisar::ast::md_to_ast_with_hooks`; call `render_html` on the rendered string
to apply the final-stage transform. The
[Rust API reference](../../peisar-book/src/docs/rust/apis.md) describes the
available contexts and controls.
