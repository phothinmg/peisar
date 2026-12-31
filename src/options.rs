//! Options that control Markdown parsing and HTML rendering.
//!
//! Use [`MarkOptions::default`] as a base when changing only a few settings.

#[cfg(feature = "npm")]
use napi_derive::napi;
use serde::{Deserialize, Serialize};
#[cfg(feature = "wasm")]
use tsify::Tsify;

/// Configuration for parsing a Markdown document and rendering its HTML.
///
/// Each field is optional. For normal use, prefer [`Default::default`] and
/// override only the settings that need to differ.
#[cfg_attr(feature = "wasm", derive(Tsify))]
#[cfg_attr(feature = "npm", napi(object))]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MarkOptions {
    /// Optional file name to attach to the parsed document.
    pub file_name: Option<String>,
    /// Generate slug IDs for headings (`h1` through `h6`) that do not already
    /// have an explicit ID. Default: `true`.
    pub heading_ids: Option<bool>,
    /// Enable GitHub Flavored Markdown extensions. Default: `true`.
    pub gfm: Option<bool>,
    /// Enable Kramdown attribute syntax. Default: `true`.
    pub kramdown: Option<bool>,
}

impl Default for MarkOptions {
    fn default() -> Self {
        Self {
            file_name: None,
            heading_ids: Some(true),
            gfm: Some(true),
            kramdown: Some(true),
        }
    }
}
