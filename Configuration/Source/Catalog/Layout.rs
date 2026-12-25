//! # LibraryExchange::Catalog::Layout: the one deterministic JSON layout
//!
//! ## Contract
//!
//! - Declares `Formatter`, `Inline`, `Inline_Rows`, `Inline_Strings` and
//!   `Render`: the inline scalar arrays, inline flat rows and two-space
//!   indentation shared by `Catalog::JSON::Fn` and `Generation::JSON::Fn`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own the layout.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub(super) mod Formatter;

pub(super) mod Inline;

pub(crate) mod Inline_Rows;

pub(crate) mod Inline_Strings;

pub(crate) mod Render;
