# Peisar documentation

This directory holds the repository-hosted documentation for Peisar.

These docs are intentionally kept outside the package registry metadata so
they can be updated between npm and crates.io releases.

## Guides

### Node.js

- [Overview](./nodejs/README.md)
- [Next.js](./nodejs/nextjs.md)
- [Vite](./nodejs/vite.md)
- [WASM environments](./nodejs/wasm.md)
- [Node.js API reference](./nodejs/apis.md)

### Browser

- [Browser usage example](https://github.com/phothinmg/peisar/tree/main/examples/browser)

### Rust

- [Overview](./rust/README.md)
- [Rust API reference](./rust/apis.md)

### Current API reference

The API references cover the single-document parser, AST access, plugins, and
the TOML/YAML utilities. The Node.js package exports `peisar`, `toml`, and
`yaml` namespaces. Rust's public modules are available without Cargo feature
flags; the `npm` feature is only needed to build the Node.js bindings:

- [Node.js API](./nodejs/apis.md)
- [Rust API](./rust/apis.md)

## Reference

- [Benchmark results](./benchmarks.md)
- [Markdown language spec](./markdown-spec.md)

## Releases

- [Release notes — 2.2.1](./release-notes/2.2.1.md)
- [Release notes — 2.2.0](./release-notes/2.2.0.md)
- [Release notes](./release-notes/2.0.1.md)
- [Full changelog](https://github.com/phothinmg/peisar/blob/main/CHANGELOG.md)
- [Security policy](https://github.com/phothinmg/peisar/blob/main/SECURITY.md) and [threat model](https://github.com/phothinmg/peisar/blob/main/SECURITY_MODEL.md)

## Package entry points

- Top-level package page: [README.md](https://github.com/phothinmg/peisar/blob/main/README.md)
- API docs on docs.rs: <https://docs.rs/peisar>
