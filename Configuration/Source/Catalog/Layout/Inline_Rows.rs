//! # LibraryExchange::Catalog::Layout::Inline_Rows: inline row arrays
//!
//! ## Contract
//!
//! - `Fn(<Rows>, <Serializer>) -> Result`: serializes a pretty array whose rows
//!   are each inline.
//!
//! ## Limits
//!
//! - A serde helper only; the shared `Render::Fn` owns the layout.

/// Serializes a pretty array whose rows are each inline.
pub(crate) fn Fn<T:Serialize, S:serde::Serializer>(
	Rows:&[T],

	Serializer:S,
) -> Result<S::Ok, S::Error> {

	let Wrapped:Vec<Inline::Struct<&T>> =
		Rows.iter().map(Inline::Struct).collect();

	Wrapped.serialize(Serializer)
}

use serde::Serialize;

use super::Inline;
