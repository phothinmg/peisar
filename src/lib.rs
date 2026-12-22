//! Markdown parsing and HTML rendering for Rust applications.
//!
//! [`Mark`] is the convenient entry point for parsing a Markdown string,
//! retrieving its AST, and rendering HTML. Parsing and rendering behavior can
//! be customized with [`MarkOptions`].
//!
//! # Example
//!
//! ```
//! use peisar::Mark;
//!
//! let mut markdown = Mark::new("# Hello".to_string(), None);
//! assert_eq!(markdown.html(), "<h1 id=\"hello\">Hello</h1>\n");
//! ```

pub mod ast;
mod options;
mod parsers;
pub mod plugin;
pub mod render;

use ast::{MarkAst, MarkDocument};
use napi::bindgen_prelude::Env;
use napi_derive::napi;
pub use options::MarkOptions;
use plugin::MarkPlugin;
use render::{RenderCache, ast_to_html};

/// A parsed Markdown document with methods to inspect its AST and render HTML.
#[napi]
pub struct Mark {
    opts: MarkOptions,
    mark_ast: ast::MarkAst,
    render_cache: RenderCache,
}
#[napi]
impl Mark {
    /// Parse Markdown source using the supplied options, or their defaults.
    ///
    /// The default options enable GFM and Kramdown extensions, generate
    /// heading IDs, and render an HTML fragment.
    ///
    /// # Example
    ///
    /// ```
    /// use peisar::Mark;
    ///
    /// let mut markdown = Mark::new("Hello".to_string(), None);
    /// assert_eq!(markdown.html(), "<p>Hello</p>\n");
    /// ```
    #[napi(constructor)]
    pub fn new(raw_md: String, options: Option<MarkOptions>) -> Self {
        let opts = options.unwrap_or(MarkOptions::default());
        let mark_ast = MarkAst::new(raw_md, Some(opts.clone()));
        Self {
            opts,
            mark_ast,
            render_cache: RenderCache::default(),
        }
    }

    /// Return a clone of the parsed document AST.
    ///
    /// Any registered plugins are applied before the AST is returned.
    #[napi(getter)]
    pub fn ast(&mut self) -> MarkDocument {
        self.mark_ast.get_ast()
    }

    /// Register a plugin to customize parsing or mutate the AST.
    ///
    /// The plugin is applied the next time [`ast`](Self::ast) or
    /// [`html`](Self::html) is called.
    #[napi(js_name = "use")]
    pub fn use_plugin(&mut self, env: Env, plugin: MarkPlugin) {
        self.mark_ast.add_plugin(env, plugin);
        self.render_cache.invalidate();
    }

    /// Enable or disable caching of rendered HTML.
    ///
    /// Caching is disabled by default. Disabling it clears any cached result.
    #[napi]
    pub fn set_html_cache_enabled(&mut self, enabled: bool) {
        self.render_cache.set_enabled(enabled);
    }

    /// Render the parsed document as HTML.
    ///
    /// Output is an HTML fragment by default. Set
    /// [`MarkOptions::fragment`] to `Some(false)` to request a complete HTML
    /// document.
    #[napi(getter)]
    pub fn html(&mut self) -> String {
        if let Some(html) = self.render_cache.get() {
            return html;
        }
        let doc = self.ast();
        let html = ast_to_html(doc, Some(self.opts.clone()));
        self.render_cache.store(&html);
        html
    }
}
