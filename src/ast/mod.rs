//! AST node types: blocks, inline, tables, lists, and link references.
//!
//! This module defines the two principal enums — [`Block`] and [`Inline`] —
//! that together make up the Markdown AST.  Supporting structs such as
//! [`Table`], [`ListItem`], [`LinkReferenceDefinition`], and
//! [`EmphasisLevel`] live here as well.

pub mod attrs;
pub mod span;

use crate::plugin::MarkPlugin;
use crate::{
    options::MarkOptions,
    parsers::{
        block::{ParserState, compute_line_starts, parse_link_ref_def_lines},
        inline::LinkRefMap,
    },
    plugin::{ParserHooks, PluginFactory, RegisteredPlugin, visit_document_mut},
};
use attrs::Attributes;
#[cfg(feature = "npm")]
use napi::bindgen_prelude::Env;
#[cfg(feature = "npm")]
use napi_derive::napi;
use serde::{Deserialize, Serialize};
use span::Span;
#[cfg(feature = "wasm")]
use tsify::Tsify;

#[cfg_attr(feature = "wasm", derive(Tsify))]
#[cfg_attr(feature = "npm", napi(object))]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MarkDocument {
    /// Always `"root"`.
    #[serde(rename = "type")]
    pub node_type: String,
    /// Optional source file name.
    pub file_name: Option<String>,
    /// Span of the whole document in the source text.
    pub pos: Span,
    /// Top-level block children.
    pub children: Vec<Block>,
    /// All link reference definitions collected from the document.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub link_references: Vec<LinkReferenceDefinition>,
}

impl Default for MarkDocument {
    fn default() -> Self {
        Self {
            node_type: "root".to_string(),
            file_name: None,
            pos: Span::default(),
            children: Vec::new(),
            link_references: Vec::new(),
        }
    }
}
impl MarkDocument {
    /// Parse a Markdown string into a [`MarkDocument`] with the given options.
    ///
    /// This is a convenience wrapper around the module's `md_to_ast` parser.
    ///
    pub fn parse(input: &str, opts: &MarkOptions, file_name: Option<String>) -> Self {
        md_to_ast(input, opts, file_name)
    }
}

/// Parse a Markdown string into a [`MarkDocument`] with the given options.
///
/// This is the primary entry point for the parser.  It performs a pre-pass
/// to collect all link reference definitions (so that reference-style links
/// can be resolved during inline parsing) and then parses the document into
/// block-level children.
///
/// # Arguments
///
/// - `input` — the raw Markdown source text (without front-matter).
/// - `opts` — rendering and heading options.
/// - `file_name` — optional file name to attach to the resulting document.
///
pub fn md_to_ast(input: &str, opts: &MarkOptions, file_name: Option<String>) -> MarkDocument {
    md_to_ast_with_hooks(input, opts, file_name, &ParserHooks::empty())
}
/// Like `md_to_ast` but with custom parser hooks.
///
/// Hooks run before the built-in block and inline matchers; the first hook
/// to claim a position wins.
pub fn md_to_ast_with_hooks(
    input: &str,
    opts: &MarkOptions,
    file_name: Option<String>,
    hooks: &ParserHooks,
) -> MarkDocument {
    let line_starts = compute_line_starts(input);
    let lines: Vec<&str> = input.lines().collect();

    // Pre-pass: collect all link reference definitions into a map so that
    // reference-style links can be resolved during inline parsing.
    let mut ref_map: LinkRefMap = LinkRefMap::new();
    let mut ref_defs: Vec<LinkReferenceDefinition> = Vec::new();
    let mut line_idx = 0;
    while line_idx < lines.len() {
        if let Some((def, lines_consumed)) =
            parse_link_ref_def_lines(&lines, line_idx, &line_starts, input)
        {
            ref_map
                .entry(def.label.clone())
                .or_insert_with(|| (def.url.clone(), def.title.clone()));
            ref_defs.push(def);
            line_idx += lines_consumed;
        } else {
            line_idx += 1;
        }
    }

    let mut p = ParserState::new(
        input,
        &lines,
        &line_starts,
        opts,
        file_name.clone(),
        &ref_map,
        hooks,
    );
    let start = p.position_at(0);

    let mut blocks = Vec::new();

    while !p.is_done() {
        if p.skip_blank_lines() {
            continue;
        }
        if let Some(block) = p.parse_block() {
            blocks.push(block);
        } else {
            p.advance(); // safety net — never loop forever
        }
    }

    let end = p.position_at(p.pos.min(p.lines.len()));

    MarkDocument {
        node_type: "root".to_string(),
        pos: Span::new(start, end),
        file_name,
        children: blocks,
        link_references: ref_defs,
    }
}
// ---------------------------------------------------------------------------
// Block-level nodes
// ---------------------------------------------------------------------------

/// Block-level nodes.
#[cfg_attr(feature = "wasm", derive(Tsify))]
#[cfg_attr(feature = "npm", napi)]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Block {
    /// `# Heading` through `###### Heading`.
    Heading {
        /// Heading level (1–6).
        level: u8,
        /// Inline content of the heading.
        children: Vec<Inline>,
        /// Source span.
        pos: Span,
        /// Optional Kramdown attributes.
        #[serde(skip_serializing_if = "Option::is_none")]
        attrs: Option<Attributes>,
    },
    /// Plain paragraph text.
    Paragraph {
        /// Inline content of the paragraph.
        children: Vec<Inline>,
        /// Source span.
        pos: Span,
        /// Optional Kramdown attributes.
        #[serde(skip_serializing_if = "Option::is_none")]
        attrs: Option<Attributes>,
    },
    /// Fenced or indented code block.
    CodeBlock {
        /// Language hint from the info string (e.g. `rust` from ` ```rust `).
        lang: Option<String>,
        /// The raw code content.
        code: String,
        /// Source span.
        pos: Span,
        /// Optional Kramdown attributes.
        #[serde(skip_serializing_if = "Option::is_none")]
        attrs: Option<Attributes>,
    },
    /// A block quote (`> ...`).  Children are re-parsed as a sub-document.
    BlockQuote {
        /// Nested block content inside the quote.
        children: Vec<Block>,
        /// Source span.
        pos: Span,
        /// Optional Kramdown attributes.
        #[serde(skip_serializing_if = "Option::is_none")]
        attrs: Option<Attributes>,
    },
    /// An ordered (`1.`) or unordered (`-`, `*`, `+`) list.
    List {
        /// `true` for ordered lists, `false` for unordered.
        ordered: bool,
        /// Ordered-list start value when it differs from one.
        #[serde(skip_serializing_if = "Option::is_none")]
        start: Option<u32>,
        /// Whether list paragraphs are rendered without `<p>` tags.
        tight: bool,
        /// The list items.
        items: Vec<ListItem>,
        /// Source span.
        pos: Span,
        /// Optional Kramdown attributes.
        #[serde(skip_serializing_if = "Option::is_none")]
        attrs: Option<Attributes>,
    },
    /// A thematic break (`---`, `***`, or `___` on a line by itself).
    ThematicBreak {
        /// Source span.
        pos: Span,
    },
    /// A raw HTML block.
    HtmlBlock {
        /// The raw HTML content.
        html: String,
        /// Source span.
        pos: Span,
        /// Optional Kramdown attributes.
        #[serde(skip_serializing_if = "Option::is_none")]
        attrs: Option<Attributes>,
    },
    /// A GFM table.
    Table {
        /// The table structure (header, rows, alignments).
        table: Table,
        /// Source span.
        pos: Span,
        /// Optional Kramdown attributes.
        #[serde(skip_serializing_if = "Option::is_none")]
        attrs: Option<Attributes>,
    },
    /// A Markdown link reference definition: `[label]: url "title"`.
    LinkReferenceDefinition {
        /// Normalized label (lowercased, trimmed).
        label: String,
        /// The destination URL.
        url: String,
        /// Optional link title.
        #[serde(skip_serializing_if = "Option::is_none")]
        title: Option<String>,
        /// Source span.
        pos: Span,
    },
    /// An HTML comment block (`<!-- ... -->`).
    Comment {
        /// The comment text (markers stripped).
        value: String,
        /// Source span.
        pos: Span,
    },
}
// ---------------------------------------------------------------------------
// Link Reference Definitions
// ---------------------------------------------------------------------------

/// A link reference definition collected at the document level.
#[cfg_attr(feature = "wasm", derive(Tsify))]
#[cfg_attr(feature = "npm", napi(object))]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LinkReferenceDefinition {
    /// Normalized label (lowercased, trimmed).
    pub label: String,
    /// The destination URL.
    pub url: String,
    /// Optional link title.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// Source span.
    pub pos: Span,
}
// ---------------------------------------------------------------------------
// Lists
// ---------------------------------------------------------------------------

/// A single list item (an `<li>`). Contains nested block content.
#[cfg_attr(feature = "wasm", derive(Tsify))]
#[cfg_attr(feature = "npm", napi(object))]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ListItem {
    /// Nested block content of the item.
    pub children: Vec<Block>,
    /// GFM task-list state: `None` = not a task, `Some` = checked / unchecked.
    #[cfg_attr(feature = "npm", napi(ts_type = "\"Unchecked\" | \"Checked\""))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub task: Option<TaskState>,
    /// Span of the item in the *sub-document* of its enclosing list.
    pub pos: Span,
}
/// GFM task-list checkbox state.
///
/// On the JavaScript side this is a string: `"Unchecked"` / `"Checked"`.
#[cfg_attr(feature = "wasm", derive(Tsify))]
#[cfg_attr(feature = "npm", napi(string_enum))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TaskState {
    /// `[ ]` — unchecked
    Unchecked,
    /// `[x]` / `[X]` — checked
    Checked,
}
// ---------------------------------------------------------------------------
// Tables
// ---------------------------------------------------------------------------

/// A GFM table.
#[cfg_attr(feature = "wasm", derive(Tsify))]
#[cfg_attr(feature = "npm", napi(object))]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Table {
    /// The header row.
    pub header: TableRow,
    /// Body rows.
    pub rows: Vec<TableRow>,
    /// Column alignment specifications (one per column).
    #[cfg_attr(
        feature = "npm",
        napi(ts_type = "(\"Default\" | \"Left\" | \"Center\" | \"Right\")[]")
    )]
    pub alignments: Vec<TableCellAlignment>,
}
/// A single table row (header or body).
#[cfg_attr(feature = "wasm", derive(Tsify))]
#[cfg_attr(feature = "npm", napi(object))]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TableRow {
    /// The cells in this row.
    pub cells: Vec<TableCell>,
}
/// A single table cell.
#[cfg_attr(feature = "wasm", derive(Tsify))]
#[cfg_attr(feature = "npm", napi(object))]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TableCell {
    /// Inline content of the cell.
    pub children: Vec<Inline>,
}
/// Column alignment for table cells.
#[cfg_attr(feature = "wasm", derive(Tsify))]
#[cfg_attr(feature = "npm", napi(string_enum, skip_typescript))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum TableCellAlignment {
    /// `:---` or `---` — default (left)
    #[default]
    Default,
    /// `:---`
    Left,
    /// `:---:`
    Center,
    /// `---:`
    Right,
}
#[cfg_attr(feature = "wasm", derive(Tsify))]
#[cfg_attr(feature = "npm", napi)]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Inline {
    /// Plain text content.
    Text {
        /// The text value.
        value: String,
        /// Source span.
        pos: Span,
    },
    /// Emphasis (`*italic*` / `**bold**` / `_italic_` / `__bold__`).
    Emphasis {
        /// Emphasis level (italic or bold).
        #[cfg_attr(feature = "npm", napi(ts_type = "\"Italic\" | \"Bold\""))]
        level: EmphasisLevel,
        /// Nested inline content.
        children: Vec<Inline>,
        /// Source span.
        pos: Span,
    },
    /// Inline code (`` `code` ``).
    Code {
        /// The code text.
        code: String,
        /// Source span.
        pos: Span,
    },
    /// Raw inline HTML (e.g. `<span>`).
    HtmlInline {
        /// The raw HTML string.
        html: String,
        /// Source span.
        pos: Span,
    },
    /// GFM strikethrough: `~~text~~`.
    Strikethrough {
        /// Nested inline content.
        children: Vec<Inline>,
        /// Source span.
        pos: Span,
    },
    /// A hard line break (two trailing spaces or backslash before newline).
    HardBreak {
        /// Source span.
        pos: Span,
    },
    /// A soft line break (ordinary newline within a paragraph).
    SoftBreak {
        /// Source span.
        pos: Span,
    },
    /// An inline image: `![alt](url)`.
    Image {
        /// Alternative text.
        alt: String,
        /// Image URL.
        url: String,
        /// Optional title.
        title: Option<String>,
        /// Source span.
        pos: Span,
    },
    /// An inline link: `[text](url)`.
    Link {
        /// Link text (inline children).
        text: Vec<Inline>,
        /// Destination URL.
        url: String,
        /// Optional link title.
        title: Option<String>,
        /// `true` if this is a GFM autolink (bare URL).
        autolink: bool,
        /// Source span.
        pos: Span,
    },
    /// A reference-style link: `[text][label]`, `[label][]`, or shortcut `[label]`.
    /// The `url` and `title` are resolved from the document's link reference
    /// definitions during parsing.
    LinkReference {
        /// Link text (inline children).
        text: Vec<Inline>,
        /// Normalized label used to look up the reference.
        label: String,
        /// Resolved destination URL.
        url: String,
        /// Optional resolved title.
        #[serde(skip_serializing_if = "Option::is_none")]
        title: Option<String>,
        /// Source span.
        pos: Span,
    },
}
/// Emphasis strength.
///
/// On the JavaScript side this is a string: `"Italic"` / `"Bold"`.
#[cfg_attr(feature = "wasm", derive(Tsify))]
#[cfg_attr(feature = "npm", napi(string_enum, skip_typescript))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum EmphasisLevel {
    /// `*italic*` / `_italic_`
    Italic,
    /// `**bold**` / `__bold__`
    Bold,
}
/// Markdown parser that produces a structured AST and supports plugins.
#[cfg_attr(feature = "npm", napi)]
pub struct MarkAst {
    ast: MarkDocument,
    /// The raw Markdown source (kept for re-parsing when parser hooks are
    /// registered after construction).
    raw_md: String,
    /// Parsing options used for (re-)parsing.
    ast_opts: MarkOptions,
    /// Registered plugins.
    plugins: Vec<RegisteredPlugin>,
    /// Whether the registered plugins have already been applied to the
    /// current AST — getters apply them exactly once instead of stacking
    /// visitor mutations on every access.
    plugins_applied: bool,
}
#[cfg_attr(feature = "npm", napi)]
impl MarkAst {
    /// Parse Markdown source into an AST using the supplied options or defaults.
    #[cfg_attr(feature = "npm", napi(constructor))]
    pub fn new(raw_md: String, options: Option<MarkOptions>) -> Self {
        let opts = options.unwrap_or_else(MarkOptions::default);
        let f_n = opts.file_name.clone();
        let ast = md_to_ast(&raw_md, &opts, f_n);

        Self {
            ast,
            raw_md,
            ast_opts: opts,
            plugins: Vec::new(),
            plugins_applied: true,
        }
    }
    /// Register a plugin whose parser hooks and visitor callbacks run when
    /// the AST is next accessed.
    #[cfg(feature = "npm")]
    pub fn add_plugin(&mut self, env: Env, plugin: MarkPlugin) {
        self.plugins.push(plugin.register(env));
        self.plugins_applied = false;
    }
    /// Register a plugin whose parser hooks and visitor callbacks run when
    /// the AST is next accessed.
    #[cfg(not(any(feature = "npm", feature = "wasm")))]
    pub fn add_plugin(&mut self, plugin: MarkPlugin) {
        self.plugins.push(plugin.register());
        self.plugins_applied = false;
    }
    /// Register a plugin whose parser hooks and visitor callbacks run when
    /// the AST is next accessed.
    #[cfg(all(feature = "wasm", not(feature = "npm")))]
    pub fn add_plugin(&mut self, plugin: MarkPlugin) {
        self.plugins.push(plugin.register());
        self.plugins_applied = false;
    }
    /// Re-parse the stored raw Markdown with the currently registered
    /// plugins' `parseBlock` / `parseInline` hooks, replacing the internal
    /// AST. Each plugin's `visitBlock` / `visitInline` callbacks run on the
    /// fresh AST immediately after.
    fn parse_plugin(&mut self) {
        // Build the hook registry from the registered JS adapters.
        let mut hooks = ParserHooks::empty();
        for p in &self.plugins {
            hooks.push(p);
        }

        self.ast = md_to_ast_with_hooks(
            &self.raw_md,
            &self.ast_opts.clone(),
            self.ast_opts.file_name.clone(),
            &hooks,
        );

        // Visitors registered before re-parse must re-apply to the fresh AST.
        for v in &mut self.plugins {
            visit_document_mut(&mut self.ast, v);
        }
    }
    /// Apply the registered plugins exactly once per registration set:
    /// re-parses when any plugin carries parse hooks, then runs visit
    /// callbacks.  Idempotent — repeated getter calls do not stack
    /// visitor mutations.
    fn ensure_plugins_applied(&mut self) {
        if self.plugins_applied || self.plugins.is_empty() {
            return;
        }
        let needs_reparse = self.plugins.iter().any(|p| {
            let p = p as &dyn PluginFactory;
            p.has_parse_hooks()
        });
        if needs_reparse {
            self.parse_plugin();
        } else {
            for v in &mut self.plugins {
                visit_document_mut(&mut self.ast, v);
            }
        }
        self.plugins_applied = true;
    }
    #[cfg_attr(feature = "npm", napi)]
    /// Remove all registered plugins.
    pub fn clear_plugins(&mut self) {
        self.plugins.clear();
        self.plugins_applied = true;
    }

    /// Return the AST, leaving this parser with an empty document.
    pub fn take_ast(&mut self) -> MarkDocument {
        self.ensure_plugins_applied();
        std::mem::take(&mut self.ast)
    }
    /// Return a clone of the AST, applying registered plugins first.
    #[cfg_attr(feature = "npm", napi)]
    pub fn get_ast(&mut self) -> MarkDocument {
        self.ensure_plugins_applied();
        self.ast.clone()
    }

    pub(crate) fn apply_html_hooks(&mut self, mut html: String) -> String {
        self.ensure_plugins_applied();
        for plugin in &mut self.plugins {
            html = PluginFactory::render_html(plugin, html);
        }
        html
    }
}
