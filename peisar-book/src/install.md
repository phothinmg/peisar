# Installation

Peisar is published on npm as a native Node.js addon powered by N-API. The
Rust source crate is no longer published to crates.io after version 2.2.0.

## Node.js

To install the native Node.js package in your project, use your preferred package manager:

```sh
npm i peisar
```

The package contains pre-built native bindings for major platforms, eliminating the need for local compilation during normal installation.

## Supported Node.js platforms

The npm package ships precompiled native N-API binaries for:

- **Linux**: x64, arm64 (GNU and musl)
- **macOS**: x64, arm64 (Apple Silicon)
- **Windows**: x64, arm64

There is no WASI/WebAssembly package in the current Node.js release.