# Node.js API reference

Peisar exports the `Mark` and `MarkAst` classes, AST types, and plugin types
from the package root:

```js
const { Mark } = require("peisar");
```

## `Mark`

```ts
new Mark(markdown: string, options?: MarkOptions)
```

| Member | Kind | Type | Description |
| --- | --- | --- | --- |
| `ast` | getter | `MarkDocument` | Parsed AST |
| `html` | getter | `string` | Rendered HTML fragment |
| `use(plugin)` | method | `void` | Register parser, visitor, or HTML hooks |
| `setHtmlCacheEnabled(enabled)` | method | `void` | Enable or disable rendered-HTML caching |

```js
const document = new Mark("# Hello **world**");
console.log(document.html); // <h1 id="hello">Hello <strong>world</strong></h1>\n
console.log(document.ast);
```

The renderer always returns a fragment. A `renderHtml` plugin hook can wrap or
otherwise transform that fragment. HTML hooks run in plugin registration order
after parsing, AST visitors, and built-in HTML rendering. When a hook returns
`undefined`, the current HTML is passed to the next hook unchanged.

HTML caching is disabled by default. When enabled, the final transformed HTML
is cached until another plugin is registered or caching is disabled.

## `MarkAst`

`MarkAst` parses Markdown and exposes its AST without rendering:

```js
const { MarkAst } = require("peisar");
const parsed = new MarkAst("# Hello");
console.log(parsed.getAst());
```

It also provides `addPlugin(plugin)`, `clearPlugins()`, and `takeAst()`.

## Options

All `MarkOptions` fields are optional:

| Property | Type | Default | Description |
| --- | --- | --- | --- |
| `gfm` | `boolean` | `true` | Enable GitHub Flavored Markdown |
| `headingIds` | `boolean` | `true` | Generate slug IDs on headings during rendering |
| `fileName` | `string` | unset | Attach a file name to the AST root |

Generated heading IDs are added only in rendered HTML and do not modify the
AST. `fileName` is available on the AST root as `fileName`.

## Plugins

A plugin can implement any combination of the following hooks:

```ts
type MarkPlugin = {
  parseBlock?: (args: [ctx: BlockParserContext]) => BlockParseResult | null;
  parseInline?: (args: [ctx: InlineParserContext]) => InlineParseResult | null;
  visitBlock?: (args: [block: Block]) => VisitorControl | null;
  visitInline?: (args: [inline: Inline]) => InlineVisitorControl | null;
  renderHtml?: (args: [html: string]) => string | null;
};
```

Each callback receives a one-element tuple, as shown in the type signatures.
For example, use `visitBlock([block])` and `renderHtml([html])`.

The hooks run in three stages:

1. `parseBlock` and `parseInline` run before the built-in parsers. Hooks run
   in registration order; the first result handles that input position.
   Block contexts include `line`, `lineIndex`, and remaining `lines`; inline
   contexts include `rest` and `index`. Return `{ block, consumed }` or
   `{ inline, consumed }`; return `undefined` to decline. Block consumption
   counts lines (at least one); inline consumption counts characters (must be
   greater than zero).
2. `visitBlock` and `visitInline` transform parsed AST nodes. Visitor controls
   support `insertBefore`, `insertAfter`, `replaceWith`, `remove`, and
   `recurse`. If `visitBlock` is omitted, traversal recurses automatically;
   otherwise return `{ recurse: true }` to visit that block's children.
3. `renderHtml` receives the final built-in HTML string and may return a new
   HTML string. Use it for document wrappers or integrate an HTML sanitizer
   explicitly. Peisar does not sanitize HTML automatically.

Registering parser hooks reparses the original source. Parser hooks and AST
visitors are applied before `ast` is returned or HTML is rendered.

JavaScript AST node `type` values use PascalCase, for example `Heading`,
`Paragraph`, `Text`, and `Link`. See the [parser hooks skill](../../../../skills/peisar-parser-hooks/SKILL.md)
and [AST visitors skill](../../../../skills/peisar-ast-visitors/SKILL.md) for
working examples, or the [full plugin guide](../../plugins/README.md) for
end-to-end examples.
