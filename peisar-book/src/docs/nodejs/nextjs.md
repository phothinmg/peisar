# Node.js usage: Next.js

Use the native `peisar` package in Next.js when Markdown parsing happens on
the server.

This guide covers the Node.js server runtime; the native addon is not
available in browser or Edge runtimes.

## Install

```sh
npm i peisar
```

## Configure Next.js

Next.js should treat `peisar` as a server-side external package so Node.js can
load the native addon from `node_modules`.

### `next.config.ts`

```ts
import type { NextConfig } from "next";

const nextConfig: NextConfig = {
  serverExternalPackages: ["peisar"],
};

export default nextConfig;
```

### `next.config.js` or `next.config.mjs`

```js
/** @type {import('next').NextConfig} */
const nextConfig = {
  serverExternalPackages: ["peisar"],
};

module.exports = nextConfig;
// or: export default nextConfig
```

## Example usage

```typescript
import { peisar } from "peisar";
import fs from "node:fs";

const content = fs.readFileSync("README.md", "utf8");
const document = new peisar.Mark(content);

export default function Home() {
  return <div dangerouslySetInnerHTML={{ __html: document.html }} />;
}
```

## When not to use the native package

Do not use the native Node.js package in environments that cannot load `.node`
bindings, such as:

- browser bundles
- Edge runtimes
- WASI-only environments

For browser-side parsing, use a browser-compatible Markdown parser.
