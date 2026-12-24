//! # LibraryExchange::Catalog::Json: deterministic catalog summary JSON
//!
//! ## Contract
//!
//! - `Fn(<Summary>) -> String`: renders the deterministic pretty JSON written
//!   to `Element/Exchange/Configuration/Generated/Catalog.json`.
//!
//! ## Limits
//!
//! - Uses the shared `Layout::Render::Fn` layout; the typed serde rows preserve
//!   the field order.

mod Document;

/// Render the deterministic catalog summary JSON.
///
/// The checked-in `Catalog.json` pins the inline scalar-array and flat
/// row-object layout; the typed serde rows preserve the field order and the
/// formatter selects inline separators for the marked values while every other
/// value uses two-space pretty indentation.
pub fn Fn(Summary:&Summary) -> String {
	let Document = Document::Struct {
		schema:"Exchange/Catalog",

		version:"1",

		counts:&Summary.Counts,

		unresolved_keys:Inline::Struct(Summary.Unresolved_Keys.as_slice()),

		elements:Summary.Elements.as_slice(),

		custom:Summary.Custom.as_slice(),
	};

	Render::Fn(&Document)
}

use crate::Catalog::Layout::Inline;
use crate::Catalog::Layout::Render;
use crate::Catalog::Model::Summary::Struct as Summary;
