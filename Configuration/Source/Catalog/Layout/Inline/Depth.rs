//! # LibraryExchange::Catalog::Layout::Inline::Depth: the nesting depth
//!
//! ## Contract
//!
//! - `Const`: nesting depth of values currently using the inline layout.
//!
//! ## Limits
//!
//! - Thread-local only.

use std::cell::Cell;

thread_local! {
	/// Nesting depth of values currently using the inline layout.
	pub(super) static Const:Cell<usize> = const { Cell::new(0) };
}
