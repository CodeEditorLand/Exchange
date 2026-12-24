//! # LibraryExchange::Generation::Json: deterministic generation JSON
//!
//! ## Contract
//!
//! - `Fn(<Summary>) -> String`: renders the deterministic pretty JSON written
//!   to `Element/Exchange/Configuration/Generated/Generation.json`.
//!
//! ## Limits
//!
//! - Uses the shared `Catalog::Layout::Render::Fn` layout; the typed serde rows
//!   preserve the field order.

use crate::Catalog::Layout::Render;
use crate::Generation::Model::Summary::Struct as Summary;

mod Document;

/// Render the deterministic derived generation catalog JSON.
pub fn Fn(Summary:&Summary) -> String {
	let Document = Document::Struct {
		schema:"Exchange/Generation",

		version:"1",

		counts:&Summary.Counts,

		owners:&Summary.Owners,

		generators:&Summary.Generators,
	};

	Render::Fn(&Document)
}
