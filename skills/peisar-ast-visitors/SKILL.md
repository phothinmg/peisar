---
name: peisar-ast-visitors
description: Transform Peisar's parsed Markdown AST in Node.js or Rust. Use when rewriting, inserting, removing, or inspecting nodes after parsing and before rendering.
---

# Peisar AST Visitors

Visitors transform existing AST nodes after parsing. They cannot recognize new
syntax; use the parser-hook API for that.

## Node.js

Register a visitor with `use()` on the `Peisar` instance. Both callbacks
receive a **one-item tuple**, not a node directly.

```js
const { peisar } = require("peisar");

const document = new peisar.Peisar("# Hello", { fragment: true });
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

| Field                   | Effect                               |
| ----------------------- | ------------------------------------ |
| `recurse: true`         | Keep the node and visit its children |
| `replaceWith: [nodes]`  | Replace the current node             |
| `remove: true`          | Remove the current node              |
| `insertBefore: [nodes]` | Insert siblings before it            |
| `insertAfter: [nodes]`  | Insert siblings after it             |

An omitted return value keeps the node but does not recurse. `recurse`
defaults to `false` — return `{ recurse: true }` (JS) or use
`VisitControl::keep_and_recurse()` (Rust) to visit children. Callbacks may
also mutate the supplied node. Traversal is pre-order, and replacement nodes
are not re-visited. If `visitBlock` is omitted, block traversal recurses
automatically so an inline-only visitor can reach inline nodes. Visitors run
when `ast`, `html`, or `frontmatter` is first accessed after registration;
registering another plugin applies the updated plugin set on the next access.

Node `type` values are PascalCase in the `ast` object: block nodes include
`Heading`, `Paragraph`, `CodeBlock`, `BlockQuote`, `List`, `Table`,
`ThematicBreak`, `HtmlBlock`, `LinkReferenceDefinition`, and `Comment`;
inline nodes include `Text`, `Emphasis`, `Code`, `HtmlInline`,
`Strikethrough`, `HardBreak`, `SoftBreak`, `Image`, `Link`, and
`LinkReference`.

## Rust

No Cargo features are required for Rust plugins. Register a `PeisarPlugin`
with `Peisar::use_plugin()` or `PeisarAst::add_plugin()`. AST node types are
available under `peisar::ast::tokens`.

```rust
use peisar::ast::tokens::Block;
use peisar::plugin::{PeisarPlugin, VisitorControl};
use peisar::Peisar;

let mut document = Peisar::new("# Hello\n".into(), None);
document.use_plugin(PeisarPlugin {
    visit_block: Some(Box::new(|mut block| {
        if let Block::Heading { level, .. } = &mut block {
            *level = (*level + 1).min(6);
        }
        Some(VisitorControl {
            recurse: Some(true),
            ..Default::default()
        })
    })),
    ..Default::default()
});
assert!(document.html().contains("<h2>Hello</h2>"));
```

`VisitorControl` supports `insert_before`, `insert_after`, `replace_with`,
`remove`, and `recurse`. See the [Rust API reference](../../peisar-book/src/docs/rust/apis.md)
and [Rust plugin example](../../examples/rust/plugin.rs) for more details.
