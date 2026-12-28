//! # LibraryExchange::Catalog::Layout::Inline::Active: the inline flag
//!
//! ## Contract
//!
//! - `Fn() -> bool`: whether the current serialized value uses the inline
//!   layout.
//!
//! ## Limits
//!
//! - Reads the thread-local nesting depth only.

/// Whether the current serialized value uses the inline layout.
pub(in crate::Catalog) fn Fn() -> bool {

	Depth::Const.with(|Depth| Depth.get() > 0)
}

use super::Depth;
