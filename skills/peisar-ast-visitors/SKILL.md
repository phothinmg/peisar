---
name: peisar-ast-visitors
description: Transform Peisar's parsed Markdown AST in Node.js or Rust. Use when rewriting, inserting, removing, or inspecting nodes after parsing and before rendering.
---

# Peisar AST Visitors

Visitors transform AST nodes after parsing. They cannot recognize new syntax;
use `parseBlock` or `parseInline` hooks for that. HTML output transformations
belong in the later `renderHtml` stage.

## Node.js

Register a visitor with `use()` on a `Mark` instance. Visitor callbacks
receive a one-item tuple:

```js
import { Mark } from "peisar";

const document = new Mark("# Hello", { headingIds: false });
document.use({
  visitBlock([block]) {
    if (block.type === "Heading") {
      return { replaceWith: [{ ...block, level: 2 }] };
    }
    return { recurse: true };
  },
});

console.log(document.html); // <h2>Hello</h2>\n
```

`visitBlock` and `visitInline` may return these optional camel-case fields:

| Field | Effect |
| --- | --- |
| `recurse: true` | Keep the node and visit its children |
| `replaceWith: [nodes]` | Replace the current node |
| `remove: true` | Remove the current node |
| `insertBefore: [nodes]` | Insert siblings before it |
| `insertAfter: [nodes]` | Insert siblings after it |

An omitted return value keeps the node but does not recurse. `recurse` defaults
to `false`; return `{ recurse: true }` to visit children. Traversal is
pre-order, and replacement nodes are not visited again. If `visitBlock` is
omitted, block traversal recurses automatically, allowing an inline-only
visitor to reach nested inline nodes.

Visitors are applied before `ast` is returned or HTML is rendered. Registering
another plugin applies the updated plugin set on the next access. Node `type`
values are PascalCase, including `Heading`, `Paragraph`, `Text`, and `Link`.

## Rust

Add the crate with `cargo add peisar`.

`peisar::plugin::PluginFactory` provides `visit_block` and `visit_inline`.
Apply a visitor directly to a parsed document with
`visit_document_mut(&mut document, &mut visitor)` from the plugin module.
`VisitControl` and `InlineVisitControl` support insertion, replacement,
removal, and child recursion.

See the [Node.js API reference](../../peisar-book/src/docs/nodejs/apis.md)
and [Rust API reference](../../peisar-book/src/docs/rust/apis.md) for API
details.
