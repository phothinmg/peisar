//! Markdown parsing and rendering with an extensible abstract syntax tree.
//!
//! Parsing logic inspired by https://github.com/progsource/maddy
//! (C++ Markdown to HTML header-only parser library)
//!
//! *********************************************************************************
//! Copyright 2026 Pho Thin Maung
//! Licensed under the Apache License, Version 2.0 (the "License"); you may not use
//! this file except in compliance with the License. You may obtain a copy of the
//! License at http://www.apache.org/licenses/LICENSE-2.0
//!
//! THIS CODE IS PROVIDED ON AN *AS IS* BASIS, WITHOUT WARRANTIES OR CONDITIONS OF ANY
//! KIND, EITHER EXPRESS OR IMPLIED, INCLUDING WITHOUT LIMITATION ANY IMPLIED
//! WARRANTIES OR CONDITIONS OF TITLE, FITNESS FOR A PARTICULAR PURPOSE,
//! MERCHANTABILITY OR NON-INFRINGEMENT.
//!
//! See the Apache Version 2.0 License for specific language governing permissions
//! and limitations under the License.
//! ***********************************************************************************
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
#[cfg(feature = "npm")]
use napi::bindgen_prelude::Env;
#[cfg(feature = "npm")]
use napi_derive::napi;
pub use options::MarkOptions;
use plugin::MarkPlugin;
use render::{RenderCache, ast_to_html};

/// A parsed Markdown document with methods to inspect its AST and render HTML.
#[cfg_attr(feature = "npm", napi)]
pub struct Mark {
    opts: MarkOptions,
    mark_ast: ast::MarkAst,
    render_cache: RenderCache,
}
#[cfg_attr(feature = "npm", napi)]
impl Mark {
    /// Parse Markdown source using the supplied options, or their defaults.
    ///
    /// The default options enable GFM, generate heading IDs, and render an
    /// HTML fragment.
    ///
    /// # Example
    ///
    /// ```
    /// use peisar::Mark;
    ///
    /// let mut markdown = Mark::new("Hello".to_string(), None);
    /// assert_eq!(markdown.html(), "<p>Hello</p>\n");
    /// ```
    #[cfg_attr(feature = "npm", napi(constructor))]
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
    #[cfg_attr(feature = "npm", napi(getter))]
    pub fn ast(&mut self) -> MarkDocument {
        self.mark_ast.get_ast()
    }

    /// Register a plugin to customize parsing or mutate the AST.
    ///
    /// The plugin is applied the next time [`ast`](Self::ast) or
    /// [`html`](Self::html) is called.
    #[cfg(feature = "npm")]
    #[napi(js_name = "use")]
    pub fn use_plugin(&mut self, env: Env, plugin: MarkPlugin) {
        self.mark_ast.add_plugin(env, plugin);
        self.render_cache.invalidate();
    }

    #[cfg(not(feature = "npm"))]
    pub fn use_plugin(&mut self, plugin: MarkPlugin) {
        self.mark_ast.add_plugin(plugin);
        self.render_cache.invalidate();
    }

    /// Enable or disable caching of rendered HTML.
    ///
    /// Caching is disabled by default. Disabling it clears any cached result.
    #[cfg_attr(feature = "npm", napi)]
    pub fn set_html_cache_enabled(&mut self, enabled: bool) {
        self.render_cache.set_enabled(enabled);
    }

    /// Render the parsed document as HTML.
    ///
    /// Output is always an HTML fragment. Use a `renderHtml` plugin hook to
    /// transform it into a complete HTML document if needed.
    #[cfg_attr(feature = "npm", napi(getter))]
    pub fn html(&mut self) -> String {
        if let Some(html) = self.render_cache.get() {
            return html;
        }
        let doc = self.ast();
        let html = ast_to_html(doc, Some(self.opts.clone()));
        let html = self.mark_ast.apply_html_hooks(html);
        self.render_cache.store(&html);
        html
    }
}
