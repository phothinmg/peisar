//! Internal Markdown parsing modules.
//!
//! These modules implement block, inline, table, and Kramdown-attribute
//! parsing used by the public AST and rendering APIs.

pub mod attrs;
pub mod block;
pub mod inline;
pub mod table;
