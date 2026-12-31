import { Mark, initSync } from "./peisar-wasm/peisar.js";
import { describe, it } from "node:test";
import { deepEqual } from "assert";
import { readFileSync } from "fs";
import { resolve } from "path";

const WASM_PATH = resolve(process.cwd(), "__test__/peisar-wasm/peisar_bg.wasm");
const BUFF = readFileSync(WASM_PATH, "base64");
initSync(Uint8Array.fromBase64(BUFF).buffer);

const parseMarkdown = (input) => {
  const pei = new Mark("\n" + input, {
    gfm: false,
  });
  return pei.html;
};

const specFilePath = resolve(process.cwd(), "specs/common_mark/v0_31_2.json");

const specs = JSON.parse(readFileSync(specFilePath, "utf8"));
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
        deepEqual(expected, actual);
        console.log(`Wasm common mark spec test for ${example} passed.`);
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
        deepEqual(expected, actual);
        console.log(`Wasm common mark spec test for ${example} passed.`);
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
    if (section == "Block quotes" || section == "List items" || section == "Lists") {
      it(`Block containers test for ${spec.example}`, () => {
        const input = spec.markdown;
        const expected = spec.html;
        const example = spec.example;
        const actual = parseMarkdown(input);
        deepEqual(expected, actual);
        console.log(`Wasm common mark spec test for ${example} passed.`);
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
        deepEqual(expected, actual);
        console.log(`Wasm common mark spec test for ${example} passed.`);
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
        deepEqual(expected, actual);
        console.log(`Wasm common mark spec test for ${example} passed.`);
      });
    }
  }
});
