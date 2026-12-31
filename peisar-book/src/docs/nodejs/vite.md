# Node.js usage: Vite

To import Markdown files as React components, use the
[`vite-plugin-peisar`](https://github.com/phothinmg/vite-plugin-peisar) plugin.
The plugin is available on [npm](https://www.npmjs.com/package/vite-plugin-peisar).

## Import Markdown with vite-plugin-peisar

The plugin lets a Vite application import Markdown as a React component, or
import its rendered HTML and original source. Install it with:

```sh
npm install vite-plugin-peisar
```

Add it to your Vite configuration alongside the React plugin:

```ts
import react from "@vitejs/plugin-react";
import { defineConfig } from "vite";
import { vitePluginPeisar } from "vite-plugin-peisar";

export default defineConfig({
  plugins: [react(), vitePluginPeisar()],
});
```

The plugin creates `src/vite-peisar-env.d.ts` with the required module
declarations. To add the declarations yourself, create that file with:

```ts
/// <reference types="vite/client" />
/// <reference types="vite-plugin-peisar/client" />
```

Import a Markdown file as a React component:

```tsx
import Guide, { html, raw } from "./guide.md";

export function Page() {
  return (
    <article>
      <Guide />
    </article>
  );
}
```

The default export renders the Markdown as a React component. Named exports
provide the rendered `html` and original `raw` Markdown. To import rendered
HTML as the default export, use the `?html` query:

```ts
import html, { raw } from "./guide.md?html";
```

See the
[`vite-plugin-peisar` README](https://github.com/phothinmg/vite-plugin-peisar#readme)
for supported extensions and plugin options.

This integration uses the native Node.js package during Vite's server-side
build. The browser-targeted WebAssembly API is available separately through
the `peisar/wasm` package entry point; the Vite plugin does not configure or
initialize it.
