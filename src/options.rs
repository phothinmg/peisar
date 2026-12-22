//! Options that control Markdown parsing and HTML rendering.
//!
//! Use [`MarkOptions::default`] as a base when changing only a few settings.

use napi_derive::napi;
use serde::{Deserialize, Serialize};

/// Configuration for parsing a Markdown document and rendering its HTML.
///
/// Each field is optional. For normal use, prefer [`Default::default`] and
/// override only the settings that need to differ.
#[napi(object)]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MarkOptions {
    /// Optional file name to attach to the parsed document.
    pub file_name: Option<String>,
    /// If `true`, emit only the body content (no `<!DOCTYPE>`, `<html>`,
    /// `<head>`, or `<body>` wrapper).  If `false`, emit a full HTML
    /// document.  Default: `true` (fragment).
    ///
    /// ```
    /// use peisar::{Mark, MarkOptions};
    ///
    /// let options = MarkOptions {
    ///     fragment: Some(false),
    ///     ..MarkOptions::default()
    /// };
    /// let mut markdown = Mark::new("Hello".to_string(), Some(options));
    /// assert!(markdown.html().starts_with("<!DOCTYPE html>"));
    /// ```
    pub fragment: Option<bool>,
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
            fragment: Some(true),
            heading_ids: Some(true),
            gfm: Some(true),
            kramdown: Some(true),
        }
    }
}
