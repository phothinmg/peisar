# Node.js API reference

The `peisar` package exports three namespaces: `peisar` for Markdown parsing
and rendering, `toml` for TOML parsing, and `yaml` for YAML parsing.

```js
const { peisar, toml, yaml } = require("peisar");
```

In ES modules, use the same named namespace exports:

```ts
import { peisar, toml, yaml } from "peisar";
```

## `peisar.Peisar`

```ts
new peisar.Peisar(markdown: string, options?: peisar.PeisarOptions)
```

| Member | Kind | Type | Description |
| --- | --- | --- | --- |
| `ast` | getter | `peisar.PeisarDocument` | Parsed AST as a JavaScript object |
| `html` | getter | `string` | Rendered HTML |
| `frontmatter` | getter | `peisar.Frontmatter` | Detected frontmatter type and raw content |
| `use(plugin)` | method | `void` | Register parser hooks, AST visitors, or both |
| `setHtmlCacheEnabled(enabled)` | method | `void` | Enable or disable this instance's rendered-HTML cache |

HTML caching is disabled by default. When enabled, the most recently rendered
HTML is retained until a plugin is registered or caching is disabled.

```js
const { peisar } = require("peisar");

const document = new peisar.Peisar("# Hello", { fragment: true });
document.use({
  visitBlock([block]) {
    if (block.type === "Heading") return { recurse: true };
  },
});
console.log(document.html);
```

## `peisar.PeisarAst`

`PeisarAst` parses Markdown and exposes its AST and frontmatter without HTML
rendering.

```js
const parsed = new peisar.PeisarAst("# Hello");
const ast = parsed.getAst();
const frontmatter = parsed.getFrontmatter();
```

The constructor accepts optional `peisar.AstOptions` (`gfm`, `kramdown`, and
`fileName`). Plugins can be registered with `addPlugin(plugin)` and removed
with `clearPlugins()`.

## Options

All `peisar.PeisarOptions` properties are optional. `peisar.AstOptions`
requires `gfm` and `kramdown`; `fileName` is optional.

| `PeisarOptions` property | Type | Default | Description |
| --- | --- | --- | --- |
| `gfm` | `boolean` | `true` | Enable GitHub Flavored Markdown |
| `kramdown` | `boolean` | `true` | Enable Kramdown block attributes |
| `fileName` | `string` | unset | Attach a file name to the AST root |
| `fragment` | `boolean` | `false` | Render a fragment instead of a full HTML document |
| `charset` | `boolean` | `true` | Include `<meta charset>` in full-document mode |
| `viewport` | `boolean` | `true` | Include `<meta name="viewport">` in full-document mode |
| `title` | `string` | unset | Set the HTML `<title>` in full-document mode |
| `bodyClass` | `string` | unset | Add classes to `<body>` in full-document mode |
| `style` | `string` | unset | Add inline CSS to `<head>` in full-document mode |
| `headingIds` | `boolean` | `false` | Generate slug IDs on `h1` through `h6` unless a heading already has an explicit ID |

`AstOptions` contains only `gfm`, `kramdown`, and `fileName`. With no options,
GFM and Kramdown parsing are enabled and a complete HTML document is rendered.

## Plugins

A plugin object may provide any combination of these optional callbacks:

```ts
type PeisarPlugin = {
  visitBlock?: (args: [block: Block]) => VisitorControl | undefined;
  visitInline?: (args: [inline: Inline]) => InlineVisitorControl | undefined;
  parseBlock?: (args: [ctx: BlockParserContext]) => BlockParseResult | undefined;
  parseInline?: (args: [ctx: InlineParserContext]) => InlineParseResult | undefined;
};
```

Visitor callbacks receive a one-element tuple. If `visitBlock` is omitted,
block traversal recurses automatically, allowing an inline-only visitor to
reach inline nodes. If a `visitBlock` callback is supplied, return
`{ recurse: true }` to visit that block's children. Visitor changes are
applied the next time `ast`, `html`, or `frontmatter` is accessed after plugin
registration.

Visitor controls use optional camel-case fields: `insertBefore`,
`insertAfter`, `replaceWith`, `remove`, and `recurse`. Parser contexts contain
`line`, `lineIndex`, and `lines` for blocks, or `rest` and `index` for inlines.
Parser hooks return a node and `consumed` count (`block` and lines for block
hooks; `inline` and characters for inline hooks). Return `undefined` to
decline the current position. Registering a parser hook causes the original
source to be parsed again with the hooks before the built-in parsers.

AST nodes and supporting types, including `Block`, `Inline`, `Span`,
`Position`, and `FrontmatterType`, are also in the `peisar` namespace.

## Frontmatter

Frontmatter is extracted from the start of the Markdown source and returned
as `{ frontmatterType, raw }`. It is not parsed or validated by the Markdown
API.

| Format | Opening | Closing |
| --- | --- | --- |
| YAML | `---` | `---` |
| TOML | `+++` | `+++` |
| JSON | `{` or optional `;;;` followed by `{` | Matching `}`; with `;;;`, a closing `;;;` is required |

The `raw` value omits YAML/TOML delimiters and contains the JSON object
without optional `;;;` delimiters. `frontmatterType` is `"Yaml"`, `"Toml"`,
`"Json"`, or `"Empty"`. Incomplete or unrecognized frontmatter yields
`"Empty"` and an empty `raw` string.

## `toml` namespace

`toml.parseToml(source)` parses TOML synchronously. `toml.parseTomlAsync(source)`
returns a `Promise`. Both return JavaScript objects; TOML datetime values are
returned as ISO-8601 strings.

```js
const value = toml.parseToml('name = "Peisar"');
```

## `yaml` namespace

- `yaml.yamlParser(yamlStr)` parses YAML text and returns a JavaScript value.
- `yaml.loadYaml(filePath)` reads a YAML file relative to the process's
  current working directory and parses it.

Invalid YAML is reported as an error. These functions parse standalone YAML;
the Markdown `frontmatter` getter only returns raw frontmatter text.
