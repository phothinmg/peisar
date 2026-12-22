# peisar — threat model

_Based on the current repository source and the trust model in
[`SECURITY.md`](SECURITY.md)._

## System overview

peisar is a library, not a service. It parses Markdown strings and provides
HTML and AST results through its Rust implementation and Node.js native addon.
The current Node.js package does not include a WASI/WebAssembly build.

The parser API has no filesystem, watcher, archive, cache, or site-generation
surface. The main trust boundary is untrusted Markdown text entering Peisar
and rendered HTML or AST data being consumed by the host application.

## Components

| Component | Code | Notes |
|---|---|---|
| Markdown parser and AST | `src/parsers/`, `src/ast/`, `src/options.rs` | Parses Markdown into source-spanned AST nodes, including GFM and parser hooks. |
| HTML renderer | `src/render/` | Renders AST nodes to HTML fragments; escapes text and attribute values, while raw HTML passes through. |
| Plugins | `src/plugin.rs` | Provides parser hooks, AST visitors, and post-render HTML transforms. |
| Public API and N-API bindings | `src/lib.rs`, `src/ast/` | Exposes `Mark`, `MarkAst`, options, AST/render/plugin APIs, and JavaScript plugin hooks. |
| Build and release | `.github/workflows/ci.yml`, `scripts/`, `package.json`, `napi.config.json`, `Cargo.toml` | Supply-chain and release-pipeline risks are out of scope **[maintainer]**. |

## Entry points and who reaches them

- Node.js: `new Mark(markdown, options?)`, followed by the `ast` or `html`
  property; `document.use(plugin)` registers parser, visitor, and rendered
  HTML hooks.
- Rust: `Mark::new` provides the high-level parse/render API.
  `peisar::ast` also exposes AST types and parsing functions.

Host applications may pass end-user Markdown to these APIs. Plugin callbacks
and render/parser options are supplied by the integrating developer and are
treated as developer-controlled.

## Assets (priority order)

1. **Integrity of rendered HTML** in downstream applications. Escaping bugs
   that let untrusted Markdown inject markup or script beyond documented raw
   HTML passthrough are in scope.
2. **Availability of host processes.** Crafted Markdown causing hangs,
   excessive resource use, stack exhaustion, or process-aborting panics is
   in scope **[maintainer]**.
3. **Memory safety** of the Rust parser and native addon integration.

## Attacker profiles

- **A1 – Untrusted Markdown author** (primary): submits Markdown, including
  Markdown, to an application that parses or renders it.
  Relevant goals are XSS through escaping defects and denial of service.
- **Trusted integrating developer:** controls parser/render options and
  plugin callbacks.
- **Not considered:** supply-chain and CI attackers; the release pipeline is
  out of scope **[maintainer]**.

## Existing controls

- Text nodes, code content, titles, and link/image attribute values are
  escaped by the HTML renderer.
- Rust ownership and types are used throughout the parser and renderer.
  The native Node.js surface is provided through napi-rs.
- Parsing is performed on caller-provided strings; the parser API does not
  read paths or files.

## Out of scope / accepted risk

- **No HTML sanitization (see `SECURITY.md`):** raw HTML blocks and inline
  HTML pass through, and link/image URL schemes are not filtered
  (`javascript:` and `data:` are not rejected). Consumers rendering
  untrusted Markdown must sanitize the resulting HTML. A host-provided
  sanitizer can be integrated using `renderHtml`. Findings limited to this
  documented behavior are accepted risk. Escaping defects in text or
  attributes remain in scope.
- **Developer-controlled inputs:** issues reachable only through trusted
  plugin callbacks or render/parser options are low priority **[maintainer]**.
- **Release pipeline and supply chain:** `.github/workflows/`, scripts,
  hooks, publishing, and third-party actions are out of scope **[maintainer]**.
- **Unsupported versions:** 1.2.x and older do not receive security fixes.

## Finding tags

- `CWE` — CWE identifier for the weakness.
- `surface` — affected API surface: `npm` (N-API addon), `rust-crate`,
  or a comma-separated combination.

## Open questions

- None outstanding.
