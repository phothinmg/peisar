# Creating Peisar plugins

Peisar plugins extend the Markdown pipeline without changing its core parser.
A plugin can implement any combination of five hooks, which run in three
stages:

| Stage | Hooks | When to use them |
| --- | --- | --- |
| Parse Markdown into AST | `parseBlock`, `parseInline` | Recognize syntax the built-in parser does not understand |
| Transform the AST | `visitBlock`, `visitInline` | Rewrite, insert, remove, or inspect parsed nodes |
| Transform rendered HTML | `renderHtml` | Wrap the fragment or pass it to an HTML sanitizer |

The built-in renderer always returns an HTML fragment. Use `renderHtml` when
you need a full document. Peisar does not sanitize raw HTML automatically.

## Node.js setup

Install Peisar and create a parser:

```sh
npm install peisar
```

```js
const { Mark } = require("peisar");

const document = new Mark("# Welcome");
document.use({
  renderHtml([html]) {
    return `<article class="markdown">\n${html}</article>`;
  },
});

console.log(document.html);
```

Every Node.js hook receives a **one-element tuple**. For example, the
rendered HTML is the first element in `[html]`, and a visitor receives
`[block]` or `[inline]`. A hook may return `undefined` to decline or leave a
value unchanged.

## 1. Add inline syntax with `parseInline`

This example turns `[[Page Name]]` into a link. The hook sees the remaining
inline text at each parser position. It reports how many Unicode characters
it consumed, including both delimiters.

```js
const { Mark } = require("peisar");

const zero = { line: 0, column: 0, offset: 0 };
const pos = { start: zero, end: zero };
const document = new Mark("Read [[Peisar Guide]] for details.");

document.use({
  parseInline([{ rest }]) {
    if (!rest.startsWith("[[")) return;

    const close = rest.indexOf("]]", 2);
    if (close === -1) return;

    const title = rest.slice(2, close);
    const consumed = Array.from(rest.slice(0, close + 2)).length;

    return {
      inline: {
        type: "Link",
        text: [{ type: "Text", value: title, pos }],
        url: `/wiki/${encodeURIComponent(title)}`,
        autolink: false,
        pos,
      },
      consumed,
    };
  },
});

console.log(document.html);
// <p>Read <a href="/wiki/Peisar%20Guide">Peisar Guide</a> for details.</p>
```

`parseInline` returns `{ inline, consumed }`. Returning nothing lets the next
registered hook or Peisar's built-in parser try that position. A zero or
missing `consumed` value declines the result. In JavaScript, `String.length`
counts UTF-16 code units, while Peisar counts Unicode characters; use
`Array.from(text).length` when a consumed segment can contain non-ASCII text.

## 2. Add block syntax with `parseBlock`

The following `!!! note` syntax creates a block quote containing a paragraph.
It maps the new syntax onto existing AST node types, so it needs no renderer
changes.

```js
const { Mark } = require("peisar");

const zero = { line: 0, column: 0, offset: 0 };
const pos = { start: zero, end: zero };
const document = new Mark("!!! note: Keep this in mind.");

document.use({
  parseBlock([{ line }]) {
    const match = /^!!! note:\s*(.+)$/.exec(line);
    if (!match) return;

    return {
      block: {
        type: "BlockQuote",
        children: [
          {
            type: "Paragraph",
            children: [{ type: "Text", value: match[1], pos }],
            pos,
          },
        ],
        pos,
      },
      consumed: 1,
    };
  },
});

console.log(document.html);
// <blockquote>
// <p>Keep this in mind.</p>
// </blockquote>
```

`parseBlock` returns `{ block, consumed }`. `consumed` is a count of source
lines and must be at least one. Its context also includes `lineIndex` and
`lines`, where `lines[0]` is the current line. Peisar calculates the returned
block's root span from the consumed lines; spans on any nested nodes are the
ones supplied by the plugin.

## 3. Rewrite nodes with visitors

Use visitors when the built-in parser already recognizes the syntax. This
example renames the visible text of every matching text node:

```js
const { Mark } = require("peisar");

const document = new Mark("Written with Peisar.");
document.use({
  visitInline([inline]) {
    if (inline.type === "Text" && inline.value === "Peisar") {
      return {
        replaceWith: [{ ...inline, value: "Peisar Markdown" }],
      };
    }
  },
});

console.log(document.html);
// <p>Written with Peisar Markdown.</p>
```

Visitor callbacks run before rendering. Return controls rather than mutating
the callback argument; the supported fields are:

| Control | Effect |
| --- | --- |
| `replaceWith: [nodes]` | Replace the current node; replacement nodes are not visited again |
| `remove: true` | Remove the current node |
| `insertBefore: [nodes]` | Insert siblings before the current node |
| `insertAfter: [nodes]` | Insert siblings after the current node |
| `recurse: true` | Visit this node's children |

If a plugin provides `visitBlock`, it must return `{ recurse: true }` for
blocks whose children should be visited. If it has no `visitBlock` callback,
block traversal recurses automatically, so an inline-only visitor can reach
nested text.

## 4. Transform final HTML with `renderHtml`

`renderHtml` receives the built-in renderer's final string, after parser hooks
and AST visitors. Use it for document wrappers:

```js
const { Mark } = require("peisar");

const document = new Mark("# Welcome");
document.use({
  renderHtml([html]) {
    return [
      "<!doctype html>",
      '<html lang="en">',
      "<body>",
      html,
      "</body>",
      "</html>",
      "",
    ].join("\n");
  },
});

console.log(document.html);
```

Or connect a sanitizer that your application already uses:

```js
document.use({
  renderHtml([html]) {
    return sanitizeHtml(html); // import and configure your chosen sanitizer
  },
});
```

This hook is an integration point, not a built-in security boundary. Select
and configure a sanitizer appropriate to the content and environment.

## 5. Combine hooks and plugins

A single plugin object can implement multiple hooks. Separate plugins are
also supported:

```js
document.use({
  parseInline(args) {
    // Return { inline, consumed } for syntax this plugin recognizes.
  },
  visitInline(args) {
    // Return visitor controls for inline nodes.
  },
  renderHtml([html]) {
    return `<main>${html}</main>`;
  },
});
```

Parser hooks are tried in registration order, and the first hook to claim a
position wins. Visitor changes are applied to the parsed AST before
rendering. HTML hooks then run in registration order, each receiving the
previous hook's output. Register parser hooks before relying on `ast` or
`html`; their registration causes Peisar to reparse the original Markdown.

## Rust

Rust implementations can use `PluginFactory` with `ParserHooks` for parsing,
then call the same trait's `render_html` method on rendered output. This
example recognizes a fixed wiki link:

```rust
use peisar::{
    MarkOptions,
    ast::{Inline, md_to_ast_with_hooks},
    plugin::{InlineParserContext, ParserHooks, PluginFactory},
    render::ast_to_html,
};

struct WikiLink;

impl PluginFactory for WikiLink {
    fn try_parse_inline(
        &self,
        ctx: &InlineParserContext,
    ) -> Option<(Inline, usize)> {
        const SYNTAX: &str = "[[peisar]]";
        if !ctx.rest.starts_with(SYNTAX) {
            return None;
        }

        let pos = Default::default();
        Some((
            Inline::Link {
                text: vec![Inline::Text {
                    value: "Peisar".into(),
                    pos: pos.clone(),
                }],
                url: "https://github.com/phothinmg/peisar".into(),
                title: None,
                autolink: false,
                pos,
            },
            SYNTAX.chars().count(),
        ))
    }

    fn render_html(&mut self, html: String) -> String {
        format!("<main>{html}</main>")
    }
}

let mut plugin = WikiLink;
let hooks = ParserHooks::empty().with(&plugin);
let ast = md_to_ast_with_hooks(
    "Read [[peisar]].",
    &MarkOptions::default(),
    None,
    &hooks,
);
let html = ast_to_html(ast, None);
let html = plugin.render_html(html);

assert!(html.contains("<a href=\"https://github.com/phothinmg/peisar\">Peisar</a>"));
```

The Rust crate is no longer published to crates.io after version 2.2.0; see
the [Rust API reference](../docs/rust/apis.md) for the current source API.
For JavaScript callback types and the complete AST node shapes, see the
[Node.js API reference](../docs/nodejs/apis.md).
