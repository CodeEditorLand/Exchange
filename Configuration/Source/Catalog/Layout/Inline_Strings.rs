//! # LibraryExchange::Catalog::Layout::Inline_Strings: inline string lists
//!
//! ## Contract
//!
//! - `Fn(<Values>, <Serializer>) -> Result`: serializes a string list inline.
//!
//! ## Limits
//!
//! - A serde helper only; the shared `Render::Fn` owns the layout.

/// Serializes a string list inline.
pub(crate) fn Fn<S:serde::Serializer>(
	Values:&[String],

	Serializer:S,
) -> Result<S::Ok, S::Error> {

	Inline::Struct(Values).serialize(Serializer)
}

use serde::Serialize;

use super::Inline;
