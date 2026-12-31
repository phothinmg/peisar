# Installation

Peisar is published on npm as a native Node.js addon powered by N-API. The
Rust library is available as the `peisar` crate on crates.io.

## Node.js

To install the native Node.js package in your project, use your preferred package manager:

```sh
npm i peisar
```

The package contains pre-built native bindings for major platforms, eliminating the need for local compilation during normal installation.

## Rust

Add Peisar to a Rust project with Cargo:

```sh
cargo add peisar
```

Or add this dependency to `Cargo.toml`:

```toml
[dependencies]
peisar = "2"
```

## Supported Node.js platforms

The npm package ships precompiled native N-API binaries for:

- **Linux**: x64, arm64 (GNU and musl)
- **macOS**: x64, arm64 (Apple Silicon)
- **Windows**: x64, arm64

The npm package also exposes its browser-targeted WebAssembly API through
`peisar/wasm`. See the [WebAssembly instructions](https://github.com/phothinmg/peisar#webassembly)
for usage and source-build details.