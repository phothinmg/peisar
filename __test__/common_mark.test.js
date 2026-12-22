const { Mark } = require("./peisar-core");
const { describe, it, after } = require("node:test");
const assert = require("assert");
const fs = require("fs");
const path = require("path");

const parseMarkdown = (input) => {
  const pei = new Mark("\n" + input, {
    gfm: false,
  });
  return pei.html;
};

describe("Mark API", () => {
  it("always renders an HTML fragment and treats Kramdown syntax as text", () => {
    const mark = new Mark("{:#intro}\n\n# Hello", { headingIds: false });
    assert.equal(mark.html, "<p>{:#intro}</p>\n<h1>Hello</h1>\n");
    assert.equal(mark.ast.children[0].attrs, undefined);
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

    assert.equal(mark.html, "<main><h1>Hello</h1>\n</main><footer></footer>");
    assert.deepEqual(stages, [
      "visit:Heading",
      "render:first",
      "render:second",
    ]);
  });
});

const specFilePath = path.resolve(
  __dirname,
  "../specs/common_mark/v0_31_2.json",
);

const specs = JSON.parse(fs.readFileSync(specFilePath, "utf8"));
// ================================================
// 1.
// Basic syntax: Tabs, Backslash escapes, Entity and numeric character references.
// Status : Fixed
// ================================================
describe("Basic syntax Tests", () => {
  for (const spec of specs) {
    const section = spec.section;
    if (
      section === "Tabs" ||
      section === "Backslash escapes" ||
      section === "Entity and numeric character references"
    ) {
      it(`Basic syntax tests for ${spec.example}`, () => {
        const input = spec.markdown;
        const expected = spec.html;
        const example = spec.example;
        const actual = parseMarkdown(input);
        assert.deepEqual(expected, actual);
        console.log(`Node JS common mark spec test for ${example} passed.`);
      });
    }
  }
});
// =========================================================
// 2.
// Simple block elements:
// Blank lines, Paragraphs, ATX headings, Setext headings,
// Thematic breaks, Indented code blocks, Fenced code blocks.
// Status : Fixed
// ==========================================================
describe("Simple Block Elements Tests", () => {
  for (const spec of specs) {
    const section = spec.section;
    if (
      section == "Blank lines" ||
      section == "Paragraphs" ||
      section == "ATX headings" ||
      section == "Setext headings" ||
      section == "Thematic breaks" ||
      section == "Indented code blocks" ||
      section == "Fenced code blocks"
    ) {
      it(`Simple block elements tests ${spec.example}`, () => {
        const input = spec.markdown;
        const expected = spec.html;
        const example = spec.example;
        const actual = parseMarkdown(input);
        assert.deepEqual(expected, actual);
        console.log(`Node JS common mark spec test for ${example} passed.`);
      });
    }
  }
});
// =========================================================
// 3.
// Block containers:
// Block quotes, List items, Lists.
// Keep list items and lists together; they’re closely related.
// Status : Fixed
// ==========================================================
describe("Block Containers Tests", () => {
  for (const spec of specs) {
    const section = spec.section;
    if (
      section == "Block quotes" ||
      section == "List items" ||
      section == "Lists"
    ) {
      it(`Block containers test for ${spec.example}`, () => {
        const input = spec.markdown;
        const expected = spec.html;
        const example = spec.example;
        const actual = parseMarkdown(input);
        assert.deepEqual(expected, actual);
        console.log(`Node JS common mark spec test for ${example} passed.`);
      });
    }
  }
});
// =========================================================
// 4.
// HTML blocks: HTML blocks
// This is substantial enough to tackle separately.
// Status : Fixed
// ==========================================================
describe("HTML blocks Tests", () => {
  for (const spec of specs) {
    const section = spec.section;
    if (section == "HTML blocks") {
      it(`HTML blocks test for ${spec.example}`, () => {
        const input = spec.markdown;
        const expected = spec.html;
        const example = spec.example;
        const actual = parseMarkdown(input);
        assert.deepEqual(expected, actual);
        console.log(`Node JS common mark spec test for ${example} passed.`);
      });
    }
  }
});
// =========================================================
// 5.
// Inline parsing:
// Code spans, Emphasis and strong emphasis, Links, Images, Autolinks,
// Raw HTML, Hard line breaks, Soft line breaks, Textual content
// ==========================================================
describe("Inline parsing Tests", () => {
  for (const spec of specs) {
    const section = spec.section;
    if (
      section == "Code spans" ||
      section == "Emphasis and strong emphasis" ||
      section == "Links" ||
      section == "Images" ||
      section == "Autolinks" ||
      section == "Raw HTML" ||
      section == "Hard line breaks" ||
      section == "Soft line breaks" ||
      section == "Textual content"
    ) {
      it(`Inline parsing tests ${spec.example}`, () => {
        const input = spec.markdown;
        const expected = spec.html;
        const example = spec.example;
        const actual = parseMarkdown(input);
        assert.deepEqual(expected, actual);
        console.log(`Node JS common mark spec test for ${example} passed.`);
      });
    }
  }
});
