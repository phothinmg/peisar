import { Mark, initSync } from "./peisar-wasm/peisar.js";
import { describe, it } from "node:test";
import { deepEqual } from "assert";
import { readFileSync } from "fs";
import { resolve } from "path";

const WASM_PATH = resolve(process.cwd(), "__test__/peisar-wasm/peisar_bg.wasm");
const BUFF = readFileSync(WASM_PATH, "base64");
initSync(Uint8Array.fromBase64(BUFF).buffer);

describe("WASM plugin API", () => {
  it("runs AST visitors and HTML hooks in registration order", () => {
    const visited = [];
    const mark = new Mark("# Hello", { headingIds: false });
    mark.use({
      visitBlock([block]) {
        visited.push(block.type);
        return { recurse: true };
      },
      renderHtml([html]) {
        return `<main>${html}</main>`;
      },
    });
    mark.use({
      renderHtml([html]) {
        return `${html}<footer></footer>`;
      },
    });

    deepEqual(mark.html, "<main><h1>Hello</h1>\n</main><footer></footer>");
    deepEqual(visited.length, 1);
  });

  it("supports block and inline parser hooks", () => {
    const zero = { line: 0, column: 0, offset: 0 };
    const pos = { start: zero, end: zero };
    const mark = new Mark("wasm-block:\n\nText @code", { gfm: false });
    mark.use({
      parseBlock([{ line }]) {
        if (line !== "wasm-block:") return;
        return {
          block: {
            type: "paragraph",
            children: [{ type: "text", value: "custom block", pos }],
            pos,
          },
          consumed: 1,
        };
      },
      parseInline([{ rest }]) {
        if (!rest.startsWith("@code")) return;
        return {
          inline: { type: "code", code: "wasm", pos },
          consumed: 5,
        };
      },
    });

    deepEqual(mark.html, "<p>custom block</p>\n<p>Text <code>wasm</code></p>\n");
  });
});
