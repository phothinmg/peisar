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
#[cfg(any(feature = "npm", not(feature = "wasm")))]
use plugin::MarkPlugin;
use render::{RenderCache, ast_to_html};
#[cfg(all(feature = "wasm", not(feature = "npm")))]
use tsify::{Ts, Tsify};
#[cfg(all(feature = "wasm", not(feature = "npm")))]
use wasm_bindgen::{JsCast, JsValue, prelude::JsError};

/// A parsed Markdown document with methods to inspect its AST and render HTML.
#[cfg_attr(feature = "npm", napi)]
#[cfg_attr(
    all(feature = "wasm", not(feature = "npm")),
    wasm_bindgen::prelude::wasm_bindgen
)]
pub struct Mark {
    opts: MarkOptions,
    mark_ast: ast::MarkAst,
    render_cache: RenderCache,
}
#[cfg_attr(feature = "npm", napi)]
#[cfg_attr(
    all(feature = "wasm", not(feature = "npm")),
    wasm_bindgen::prelude::wasm_bindgen
)]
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
    #[cfg(any(not(feature = "wasm"), feature = "npm"))]
    pub fn new(raw_md: String, options: Option<MarkOptions>) -> Self {
        let opts = options.unwrap_or(MarkOptions::default());
        let mark_ast = MarkAst::new(raw_md, Some(opts.clone()));
        Self {
            opts,
            mark_ast,
            render_cache: RenderCache::default(),
        }
    }

    #[cfg(all(feature = "wasm", not(feature = "npm")))]
    #[wasm_bindgen::prelude::wasm_bindgen(constructor)]
    pub fn new(raw_md: String, options: Option<Ts<MarkOptions>>) -> Result<Self, JsError> {
        let opts = options
            .map(|value| value.to_rust())
            .transpose()
            .map_err(|error| JsError::new(&error.to_string()))?
            .unwrap_or_default();
        let mark_ast = MarkAst::new(raw_md, Some(opts.clone()));
        Ok(Self {
            opts,
            mark_ast,
            render_cache: RenderCache::default(),
        })
    }

    /// Return a clone of the parsed document AST.
    ///
    /// Any registered plugins are applied before the AST is returned.
    #[cfg_attr(feature = "npm", napi(getter))]
    #[cfg(any(not(feature = "wasm"), feature = "npm"))]
    pub fn ast(&mut self) -> MarkDocument {
        self.mark_ast.get_ast()
    }

    #[cfg(all(feature = "wasm", not(feature = "npm")))]
    #[wasm_bindgen::prelude::wasm_bindgen(getter)]
    pub fn ast(&mut self) -> Result<Ts<MarkDocument>, JsError> {
        self.mark_ast
            .get_ast()
            .into_ts()
            .map_err(|error| JsError::new(&error.to_string()))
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

    #[cfg(not(any(feature = "npm", feature = "wasm")))]
    pub fn use_plugin(&mut self, plugin: MarkPlugin) {
        self.mark_ast.add_plugin(plugin);
        self.render_cache.invalidate();
    }

    #[cfg(all(feature = "wasm", not(feature = "npm")))]
    #[wasm_bindgen::prelude::wasm_bindgen(js_name = use)]
    pub fn use_plugin(&mut self, plugin: JsValue) -> Result<(), JsError> {
        let visit_block = wasm_plugin_callback(&plugin, "visitBlock")?;
        let visit_inline = wasm_plugin_callback(&plugin, "visitInline")?;
        let parse_block = wasm_plugin_callback(&plugin, "parseBlock")?;
        let parse_inline = wasm_plugin_callback(&plugin, "parseInline")?;
        let render_html = wasm_plugin_callback(&plugin, "renderHtml")?;

        let mut adapter = plugin::MarkPlugin::default();
        adapter.visit_block = visit_block.map(|callback| {
            Box::new(move |block| invoke_wasm_plugin(&callback, "visitBlock", &block))
                as plugin::BlockCallback
        });
        adapter.visit_inline = visit_inline.map(|callback| {
            Box::new(move |inline| invoke_wasm_plugin(&callback, "visitInline", &inline))
                as plugin::InlineCallback
        });
        adapter.parse_block = parse_block.map(|callback| {
            Box::new(move |context| invoke_wasm_plugin(&callback, "parseBlock", &context))
                as plugin::BlockParseCallback
        });
        adapter.parse_inline = parse_inline.map(|callback| {
            Box::new(move |context| invoke_wasm_plugin(&callback, "parseInline", &context))
                as plugin::InlineParseCallback
        });
        adapter.render_html = render_html.map(|callback| {
            Box::new(move |html: String| {
                let argument = JsValue::from_str(&html);
                let result = callback
                    .call1(&JsValue::UNDEFINED, &js_sys::Array::of1(&argument))
                    .unwrap_or_else(|error| {
                        wasm_bindgen::throw_str(&format!("renderHtml callback failed: {error:?}"))
                    });
                if result.is_null() || result.is_undefined() {
                    None
                } else {
                    Some(result.as_string().unwrap_or_else(|| {
                        wasm_bindgen::throw_str(
                            "renderHtml callback must return a string, null, or undefined",
                        )
                    }))
                }
            }) as plugin::RenderHtmlCallback
        });

        self.mark_ast.add_plugin(adapter);
        self.render_cache.invalidate();
        Ok(())
    }

    /// Enable or disable caching of rendered HTML.
    ///
    /// Caching is disabled by default. Disabling it clears any cached result.
    #[cfg_attr(feature = "npm", napi)]
    #[cfg_attr(
        all(feature = "wasm", not(feature = "npm")),
        wasm_bindgen::prelude::wasm_bindgen
    )]
    pub fn set_html_cache_enabled(&mut self, enabled: bool) {
        self.render_cache.set_enabled(enabled);
    }

    /// Render the parsed document as HTML.
    ///
    /// Output is always an HTML fragment. Use a `renderHtml` plugin hook to
    /// transform it into a complete HTML document if needed.
    #[cfg_attr(feature = "npm", napi(getter))]
    #[cfg_attr(
        all(feature = "wasm", not(feature = "npm")),
        wasm_bindgen::prelude::wasm_bindgen(getter)
    )]
    pub fn html(&mut self) -> String {
        if let Some(html) = self.render_cache.get() {
            return html;
        }
        let doc = self.mark_ast.get_ast();
        let html = ast_to_html(doc, Some(self.opts.clone()));
        let html = self.mark_ast.apply_html_hooks(html);
        self.render_cache.store(&html);
        html
    }
}

#[cfg(all(feature = "wasm", not(feature = "npm")))]
fn wasm_plugin_callback(plugin: &JsValue, name: &str) -> Result<Option<js_sys::Function>, JsError> {
    if !plugin.is_object() {
        return Err(JsError::new("A plugin must be an object"));
    }

    let callback = js_sys::Reflect::get(plugin, &JsValue::from_str(name)).map_err(|error| {
        JsError::new(&format!(
            "Could not read plugin callback '{name}': {error:?}"
        ))
    })?;
    if callback.is_null() || callback.is_undefined() {
        return Ok(None);
    }

    callback
        .dyn_into::<js_sys::Function>()
        .map(Some)
        .map_err(|_| JsError::new(&format!("Plugin callback '{name}' must be a function")))
}

#[cfg(all(feature = "wasm", not(feature = "npm")))]
fn invoke_wasm_plugin<T, R>(callback: &js_sys::Function, name: &str, value: &T) -> Option<R>
where
    T: Tsify + serde::Serialize,
    T::JsType: JsCast + Clone,
    R: Tsify + serde::de::DeserializeOwned,
    R::JsType: JsCast + Clone,
{
    let value = value
        .into_ts()
        .unwrap_or_else(|error| wasm_bindgen::throw_str(&error.to_string()))
        .js_value();
    let result = callback
        .call1(&JsValue::UNDEFINED, &js_sys::Array::of1(&value))
        .unwrap_or_else(|error| {
            wasm_bindgen::throw_str(&format!("{name} callback failed: {error:?}"))
        });
    if result.is_null() || result.is_undefined() {
        return None;
    }

    Ts::<R>::new_unchecked(result)
        .to_rust()
        .map(Some)
        .unwrap_or_else(|error| {
            wasm_bindgen::throw_str(&format!(
                "{name} callback returned an invalid value: {error}"
            ))
        })
}
