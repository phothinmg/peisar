const { peisar } = require("./peisar-core");
const { describe, it } = require("node:test");
const assert = require("node:assert/strict");

const createParser = () => new peisar.Peisar(
    "# title\n\n[[inline]]\n\n@@block\n",
    { fragment: true },
);

describe("Plugin tests", () => {
    it("runs inline visitors without a block visitor", () => {
        const document = new peisar.Peisar("# hello\n\nparagraph\n", { fragment: true });
        document.use({
            visitInline([inline]) {
                if (inline.type === "Text") {
                    return { insertAfter: [{ ...inline, value: inline.value.toUpperCase() }] };
                }
            },
        });

        const ast = document.ast;
        assert.deepEqual(ast.children[0].children.map(({ value }) => value), ["hello", "HELLO"]);
        assert.deepEqual(ast.children[1].children.map(({ value }) => value), ["paragraph", "PARAGRAPH"]);
    });

    it("runs all four plugin callbacks", () => {
        const document = createParser();
        document.use({
            visitBlock([block]) {
                if (block.type === "Heading") {
                    return {
                        insertAfter: [{
                            type: "ThematicBreak",
                            pos: { start: { line: 0, column: 0, offset: 0 }, end: { line: 0, column: 0, offset: 0 } },
                        }],
                        recurse: true,
                    };
                }
                return { recurse: true };
            },
            visitInline([inline]) {
                if (inline.type === "Text") {
                    return { insertAfter: [{ ...inline, value: inline.value.toUpperCase() }] };
                }
            },
            parseBlock([ctx]) {
                if (ctx.line === "@@block") {
                    return {
                        block: {
                            type: "ThematicBreak",
                            pos: {
                                start: { line: 0, column: 0, offset: 0 },
                                end: { line: 0, column: 0, offset: 0 },
                            },
                        },
                        consumed: 1,
                    };
                }
            },
            parseInline([ctx]) {
                if (ctx.rest.startsWith("[[inline]]")) {
                    return {
                        inline: {
                            type: "Text",
                            value: "hooked",
                            pos: {
                                start: { line: 0, column: 0, offset: 0 },
                                end: { line: 0, column: 0, offset: 0 },
                            },
                        },
                        consumed: 10,
                    };
                }
            },
        });

        const ast = document.ast;
        assert.equal(ast.children[0].type, "Heading");
        assert.deepEqual(ast.children[0].children.map(({ value }) => value), ["title", "TITLE"]);
        assert.equal(ast.children[1].type, "ThematicBreak");
        assert.deepEqual(ast.children[2].children.map(({ value }) => value), ["hooked", "HOOKED"]);
        assert.equal(ast.children[3].type, "ThematicBreak");
    });
});
