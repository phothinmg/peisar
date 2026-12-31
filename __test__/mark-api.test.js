import { Mark } from "./peisar-core/index.mjs";
import { describe, it } from "node:test";
import { equal, deepEqual } from "assert";

describe("Mark API", () => {
  it("always renders an HTML fragment and treats Kramdown syntax", () => {
    const mark = new Mark("{:#intro}\n\n# Hello", { headingIds: false });
    equal(mark.html, '<p id="intro"></p>\n<h1>Hello</h1>\n');
    equal(mark.ast.children[0].attrs.id, "intro");
  });

  it("runs renderHtml after AST visitors and in plugin registration order", () => {
    const stages = [];
    const mark = new Mark("# Hello", { headingIds: false });
    mark.use({
      visitBlock([block]) {
        stages.push(`visit:${block.type}`);
        return { recurse: true };
      },
      renderHtml([html]) {
        stages.push("render:first");
        return `<main>${html}</main>`;
      },
    });
    mark.use({
      renderHtml([html]) {
        stages.push("render:second");
        return `${html}<footer></footer>`;
      },
    });

    equal(mark.html, "<main><h1>Hello</h1>\n</main><footer></footer>");
    deepEqual(stages, ["visit:Heading", "render:first", "render:second"]);
  });
});
