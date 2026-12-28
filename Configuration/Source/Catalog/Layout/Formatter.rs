//! # LibraryExchange::Catalog::Layout::Formatter: the inline JSON formatter
//!
//! ## Contract
//!
//! - `Struct`: pretty JSON formatter that switches to inline separators inside
//!   `Inline` values, preserving the checked-in `Catalog.json` layout.
//!
//! ## Limits
//!
//! - A formatter state only; `ImplFormatter` owns the trait impl.

mod ImplFormatter;

/// Pretty JSON formatter that switches to inline separators inside `Inline`
/// values, preserving the checked-in `Catalog.json` layout.
pub(super) struct Struct {

	pub(super) Pretty:PrettyFormatter<'static>,
}

use serde_json::ser::PrettyFormatter;
