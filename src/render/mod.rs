//! Rendering of parsed Markdown ASTs as HTML.
//!
//! Use [`ast_to_html`] for a one-step conversion or [`AstToHtml`] when
//! rendering a document incrementally.

use crate::{
    ast::{
        Block, EmphasisLevel, Inline, ListItem, MarkDocument, Table as AstTable,
        TableCellAlignment, TaskState, attrs::Attributes,
    },
    options::MarkOptions,
};
use std::collections::HashMap;

#[derive(Default)]
pub(crate) struct RenderCache {
    enabled: bool,
    cached_html: Option<String>,
}
impl RenderCache {
    pub(crate) fn set_enabled(&mut self, enabled: bool) {
        self.enabled = enabled;
        if !enabled {
            self.invalidate();
        }
    }

    pub(crate) fn get(&self) -> Option<String> {
        if self.enabled {
            self.cached_html.clone()
        } else {
            None
        }
    }

    pub(crate) fn store(&mut self, html: &str) {
        if self.enabled {
            self.cached_html = Some(html.to_string());
        }
    }

    pub(crate) fn invalidate(&mut self) {
        self.cached_html = None;
    }
}

/// Render a document AST to HTML with the supplied options.
///
/// Pass `None` to use [`MarkOptions::default`].
pub fn ast_to_html(doc: MarkDocument, opts: Option<MarkOptions>) -> String {
    let mut r = AstToHtml::new(opts);
    r.render_document(&doc);
    r.finish()
}

/// Stateful renderer for converting AST nodes into HTML.
pub struct AstToHtml {
    out: String,
    /// When `true`, inline text is HTML-escaped.
    escape: bool,
    opts: MarkOptions,
    heading_id_counts: HashMap<String, usize>,
}
impl AstToHtml {
    /// Create a new renderer with the given options.
    ///
    /// Pass `None` to use [`MarkOptions::default`] (fragment mode).
    pub fn new(opts: Option<MarkOptions>) -> Self {
        let options = if opts.is_none() {
            MarkOptions::default()
        } else {
            opts.unwrap()
        };
        Self {
            out: String::new(),
            escape: true,
            opts: options,
            heading_id_counts: HashMap::new(),
        }
    }
    /// Consume the renderer and return the HTML string.
    pub fn finish(self) -> String {
        self.out
    }
    /// Render a [`MarkDocument`] and return the HTML string immediately
    /// (consuming the renderer).
    ///
    /// This is a convenience wrapper around [`render_document`](Self::render_document)
    /// + [`finish`](Self::finish).
    ///
    #[allow(unused)]
    pub fn render_document_owned(mut self, doc: &MarkDocument) -> String {
        self.render_document(doc);
        self.finish()
    }
    fn esc(&mut self, text: &str) {
        if self.escape {
            for c in text.chars() {
                match c {
                    '&' => self.out.push_str("&amp;"),
                    '<' => self.out.push_str("&lt;"),
                    '>' => self.out.push_str("&gt;"),
                    '"' => self.out.push_str("&quot;"),
                    _ => self.out.push(c),
                }
            }
        } else {
            self.out.push_str(text);
        }
    }
    /// Emit Kramdown attributes as an HTML attribute string (with a leading
    /// space if non-empty).
    fn emit_attrs(&mut self, attrs: Option<&Attributes>) {
        if let Some(a) = attrs {
            let s = a.to_html_attr_string();
            if !s.is_empty() {
                self.out.push(' ');
                self.out.push_str(&s);
            }
        }
    }

    // -----------------------------------------------------------------------
    // Top-level entry
    // -----------------------------------------------------------------------

    /// Render a full [`MarkDocument`] into the internal buffer.
    ///
    /// When `MarkOptions::fragment` is `true` (the default) only the body
    /// content is emitted.  When `false`, a complete `<!DOCTYPE html>`
    /// document with `<html>`, `<head>`, and `<body>` wrappers is produced.
    pub fn render_document(&mut self, doc: &MarkDocument) {
        if self.opts.fragment.unwrap_or(true) {
            for b in &doc.children {
                self.render_block(b);
            }
        } else {
            self.out.push_str("<!DOCTYPE html>\n<html>\n<head>\n");
            self.out.push_str("</head>\n<body");
            self.out.push_str(">\n");
            for b in &doc.children {
                self.render_block(b);
            }
            self.out.push_str("</body>\n</html>\n");
        }
    }

    // -----------------------------------------------------------------------
    // Blocks
    // -----------------------------------------------------------------------

    /// Render a single block-level node.
    pub fn render_block(&mut self, block: &Block) {
        match block {
            Block::Heading {
                level,
                children,
                attrs,
                ..
            } => {
                self.out.push_str(&format!("<h{}", level));
                if self.opts.heading_ids == Some(true)
                    && attrs.as_ref().and_then(|a| a.id.as_ref()).is_none()
                {
                    if let Some(id) = self.next_heading_id(children) {
                        self.out.push_str(" id=\"");
                        self.out.push_str(&id);
                        self.out.push('"');
                    }
                }
                self.emit_attrs(attrs.as_ref());
                self.out.push('>');
                for inline in children {
                    self.render_inline(inline);
                }

                self.out.push_str(&format!("</h{}>\n", level));
            }
            Block::Paragraph {
                children, attrs, ..
            } => {
                self.out.push_str("<p");
                self.emit_attrs(attrs.as_ref());
                self.out.push('>');
                for inline in children {
                    self.render_inline(inline);
                }
                self.out.push_str("</p>\n");
            }
            Block::CodeBlock {
                lang, code, attrs, ..
            } => {
                self.out.push_str("<pre><code");
                if let Some(l) = lang {
                    if !l.is_empty() {
                        self.out.push_str(" class=\"language-");
                        self.esc_no_quote(l);
                        self.out.push_str("\"");
                    }
                }
                self.emit_attrs(attrs.as_ref());
                self.out.push('>');
                // Code blocks are never escaped for *content* when we want
                // raw output, but we must escape < > & for valid HTML.
                self.esc(code);
                self.out.push_str("</code></pre>\n");
            }
            Block::BlockQuote {
                children, attrs, ..
            } => {
                self.out.push_str("<blockquote");
                self.emit_attrs(attrs.as_ref());
                self.out.push_str(">\n");
                for b in children {
                    self.render_block(b);
                }
                self.out.push_str("</blockquote>\n");
            }
            Block::List {
                ordered,
                start,
                tight,
                items,
                attrs,
                ..
            } => {
                let tag = if *ordered { "ol" } else { "ul" };
                self.out.push('<');
                self.out.push_str(tag);
                if let Some(start) = start {
                    self.out.push_str(&format!(" start=\"{start}\""));
                }
                self.emit_attrs(attrs.as_ref());
                self.out.push_str(">\n");
                for item in items {
                    self.render_list_item(item, *tight);
                }
                self.out.push_str(&format!("</{}>\n", tag));
            }
            Block::ThematicBreak { .. } => {
                self.out.push_str("<hr />\n");
            }
            Block::HtmlBlock { html, .. } => {
                self.out.push_str(html);
                if !html.ends_with('\n') {
                    self.out.push('\n');
                }
            }
            Block::Table { table, attrs, .. } => {
                self.render_table(table, attrs);
            }
            Block::LinkReferenceDefinition { .. } => {
                // Not rendered as visible HTML.
            }
            Block::Comment { value, .. } => {
                if value.is_empty() {
                    self.out.push_str("<!-- -->\n");
                } else {
                    self.out.push_str("<!-- ");
                    self.out.push_str(value);
                    self.out.push_str(" -->\n");
                }
            }
        }
    }

    /// Render a single list item (`<li>`).
    fn render_list_item(&mut self, item: &ListItem, tight_list: bool) {
        self.out.push_str("<li");
        if let Some(task) = &item.task {
            let checked = matches!(task, TaskState::Checked);
            self.out.push_str(" class=\"task-list-item\"");
            if checked {
                self.out.push_str(" data-checked=\"true\"");
            }
        }
        self.out.push('>');
        if let Some(task) = &item.task {
            let checked = matches!(task, TaskState::Checked);
            self.out
                .push_str("<input type=\"checkbox\" class=\"task-list-item-checkbox\"");
            if checked {
                self.out.push_str(" checked");
            }
            self.out.push_str(" disabled> ");
        }
        // Render nested blocks.  If the item contains a single paragraph we
        // render it inline (no wrapping <p>) per CommonMark rendering
        // convention for tight lists.
        if tight_list {
            let mut previous_was_paragraph = false;
            let mut rendered_block = false;
            for block in &item.children {
                match block {
                    Block::Paragraph { children, .. } => {
                        if previous_was_paragraph {
                            self.out.push('\n');
                        }
                        for inline in children {
                            self.render_inline(inline);
                        }
                        previous_was_paragraph = true;
                        rendered_block = true;
                    }
                    _ => {
                        if previous_was_paragraph || !rendered_block {
                            self.out.push('\n');
                        }
                        self.render_block(block);
                        previous_was_paragraph = false;
                        rendered_block = true;
                    }
                }
            }
        } else {
            if !item.children.is_empty() {
                self.out.push('\n');
            }
            for b in &item.children {
                self.render_block(b);
            }
        }
        self.out.push_str("</li>\n");
    }

    /// Render a GFM table.
    fn render_table(&mut self, table: &AstTable, attrs: &Option<Attributes>) {
        self.out.push_str("<table");
        self.emit_attrs(attrs.as_ref());
        self.out.push_str(">\n<thead>\n<tr>\n");
        // Header
        for (i, cell) in table.header.cells.iter().enumerate() {
            self.out.push_str("<th");
            self.emit_align(table.alignments.get(i));
            self.out.push('>');
            for inline in &cell.children {
                self.render_inline(inline);
            }
            self.out.push_str("</th>\n");
        }
        self.out.push_str("</tr>\n</thead>\n");
        // Body rows
        if !table.rows.is_empty() {
            self.out.push_str("<tbody>\n");
            for row in &table.rows {
                self.out.push_str("<tr>\n");
                for (i, cell) in row.cells.iter().enumerate() {
                    self.out.push_str("<td");
                    self.emit_align(table.alignments.get(i));
                    self.out.push('>');
                    for inline in &cell.children {
                        self.render_inline(inline);
                    }
                    self.out.push_str("</td>\n");
                }
                self.out.push_str("</tr>\n");
            }
            self.out.push_str("</tbody>\n");
        }
        self.out.push_str("</table>\n");
    }

    /// Emit a `style="text-align: …"` attribute for a table column alignment.
    fn emit_align(&mut self, align: Option<&TableCellAlignment>) {
        if let Some(a) = align {
            let css = match a {
                TableCellAlignment::Default | TableCellAlignment::Left => return,
                TableCellAlignment::Center => "text-align: center",
                TableCellAlignment::Right => "text-align: right",
            };
            self.out.push_str(" style=\"");
            self.out.push_str(css);
            self.out.push('"');
        }
    }

    fn next_heading_id(&mut self, children: &[Inline]) -> Option<String> {
        let mut text = String::new();
        append_heading_text(children, &mut text);
        let base = heading_slug(&text)?;
        let count = self.heading_id_counts.entry(base.clone()).or_default();
        let id = if *count == 0 {
            base
        } else {
            format!("{base}-{}", *count)
        };
        *count += 1;
        Some(id)
    }

    // -----------------------------------------------------------------------
    // Inlines
    // -----------------------------------------------------------------------

    /// Render a single inline-level node.
    pub fn render_inline(&mut self, inline: &Inline) {
        match inline {
            Inline::Text { value, .. } => {
                self.esc(value);
            }
            Inline::Emphasis {
                level, children, ..
            } => {
                let (open, close) = match level {
                    EmphasisLevel::Italic => ("<em>", "</em>"),
                    EmphasisLevel::Bold => ("<strong>", "</strong>"),
                };
                self.out.push_str(open);
                for child in children {
                    self.render_inline(child);
                }
                self.out.push_str(close);
            }
            Inline::Code { code, .. } => {
                self.out.push_str("<code>");
                self.esc(code);
                self.out.push_str("</code>");
            }
            Inline::HtmlInline { html, .. } => {
                // Raw HTML — emit as-is.
                self.out.push_str(html);
            }
            Inline::Strikethrough { children, .. } => {
                self.out.push_str("<del>");
                for child in children {
                    self.render_inline(child);
                }
                self.out.push_str("</del>");
            }
            Inline::HardBreak { .. } => {
                self.out.push_str("<br />\n");
            }
            Inline::SoftBreak { .. } => {
                self.out.push('\n');
            }
            Inline::Image {
                alt, url, title, ..
            } => {
                self.out.push_str("<img src=\"");
                self.esc_attr(&encode_url(url));
                self.out.push_str("\" alt=\"");
                self.esc(alt);
                self.out.push('"');
                if let Some(t) = title {
                    self.out.push_str(" title=\"");
                    self.esc(t);
                    self.out.push('"');
                }
                self.out.push_str(" />");
            }
            Inline::Link {
                text, url, title, ..
            } => {
                self.out.push_str("<a href=\"");
                self.esc_attr(&encode_url(url));
                self.out.push('"');
                if let Some(t) = title {
                    self.out.push_str(" title=\"");
                    self.esc(t);
                    self.out.push('"');
                }
                self.out.push('>');
                for child in text {
                    self.render_inline(child);
                }
                self.out.push_str("</a>");
            }
            Inline::LinkReference {
                text, url, title, ..
            } => {
                self.out.push_str("<a href=\"");
                self.esc_attr(&encode_url(url));
                self.out.push('"');
                if let Some(t) = title {
                    self.out.push_str(" title=\"");
                    self.esc(t);
                    self.out.push('"');
                }
                self.out.push('>');
                for child in text {
                    self.render_inline(child);
                }
                self.out.push_str("</a>");
            }
        }
    }

    // -----------------------------------------------------------------------
    // Small helpers
    // -----------------------------------------------------------------------

    /// Escape text for use inside an HTML attribute value (escapes `&`, `"`,
    /// `<`, `>`).
    fn esc_attr(&mut self, text: &str) {
        for c in text.chars() {
            match c {
                '&' => self.out.push_str("&amp;"),
                '"' => self.out.push_str("&quot;"),
                '<' => self.out.push_str("&lt;"),
                '>' => self.out.push_str("&gt;"),
                _ => self.out.push(c),
            }
        }
    }

    /// Escape text without escaping single quotes — used for class names and
    /// other attribute values that won't contain `'`.
    fn esc_no_quote(&mut self, text: &str) {
        for c in text.chars() {
            match c {
                '&' => self.out.push_str("&amp;"),
                '"' => self.out.push_str("&quot;"),
                '<' => self.out.push_str("&lt;"),
                '>' => self.out.push_str("&gt;"),
                _ => self.out.push(c),
            }
        }
    }
}

impl Default for AstToHtml {
    fn default() -> Self {
        Self::new(None)
    }
}

fn encode_url(url: &str) -> String {
    let mut encoded = String::with_capacity(url.len());
    for byte in url.bytes() {
        if byte.is_ascii_alphanumeric()
            || matches!(
                byte,
                b'-' | b'.'
                    | b'_'
                    | b'~'
                    | b':'
                    | b'/'
                    | b'?'
                    | b'#'
                    | b'@'
                    | b'!'
                    | b'$'
                    | b'&'
                    | b'\''
                    | b'('
                    | b')'
                    | b'*'
                    | b'+'
                    | b','
                    | b';'
                    | b'='
                    | b'%'
            )
        {
            encoded.push(byte as char);
        } else {
            use std::fmt::Write as _;
            write!(encoded, "%{byte:02X}").expect("writing to a String cannot fail");
        }
    }
    encoded
}

fn append_heading_text(inlines: &[Inline], text: &mut String) {
    for inline in inlines {
        match inline {
            Inline::Text { value, .. } => text.push_str(value),
            Inline::Emphasis { children, .. } | Inline::Strikethrough { children, .. } => {
                append_heading_text(children, text)
            }
            Inline::Code { code, .. } => text.push_str(code),
            Inline::HtmlInline { html, .. } => {
                let mut in_tag = false;
                for ch in html.chars() {
                    match ch {
                        '<' => in_tag = true,
                        '>' => in_tag = false,
                        _ if !in_tag => text.push(ch),
                        _ => {}
                    }
                }
            }
            Inline::HardBreak { .. } | Inline::SoftBreak { .. } => text.push(' '),
            Inline::Image { alt, .. } => text.push_str(alt),
            Inline::Link { text: label, .. } | Inline::LinkReference { text: label, .. } => {
                append_heading_text(label, text)
            }
        }
    }
}

fn heading_slug(text: &str) -> Option<String> {
    let mut slug = String::new();
    let mut separator_pending = false;
    for ch in text.trim().to_lowercase().chars() {
        if ch.is_alphanumeric() {
            if separator_pending && !slug.is_empty() {
                slug.push('-');
            }
            slug.push(ch);
            separator_pending = false;
        } else if ch.is_whitespace() || ch == '-' {
            separator_pending = !slug.is_empty();
        }
    }
    (!slug.is_empty()).then_some(slug)
}

#[cfg(test)]
mod tests {
    use super::RenderCache;

    #[test]
    fn cache_is_disabled_by_default_and_cleared_when_disabled() {
        let mut cache = RenderCache::default();
        cache.store("rendered");
        assert!(cache.get().is_none());

        cache.set_enabled(true);
        cache.store("rendered");
        assert_eq!(cache.get().as_deref(), Some("rendered"));

        cache.set_enabled(false);
        assert!(cache.get().is_none());
    }
}
