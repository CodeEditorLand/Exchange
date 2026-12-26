//! # LibraryExchange::Catalog::Layout::Render: render one catalog document
//!
//! ## Contract
//!
//! - `Fn(<Document>) -> String`: renders one catalog document with the shared
//!   deterministic layout: inline scalar arrays, inline flat rows and two-space
//!   indentation.
//!
//! ## Limits
//!
//! - Returns an empty string when serialization fails.

/// Render one catalog document with the shared deterministic layout.
///
/// `Catalog::JSON::Fn` and `Generation::JSON::Fn` reuse this renderer so the
/// inline scalar arrays, inline flat rows and two-space indentation stay one
/// implementation.
pub(crate) fn Fn<T:Serialize>(Document:&T) -> String {

	let mut Out:Vec<u8> = Vec::new();

	let mut Writer = Serializer::with_formatter(
		&mut Out,

		Formatter::Struct { Pretty:PrettyFormatter::new() },
	);

	if Document.serialize(&mut Writer).is_err() {
		return String::new();
	}

	drop(Writer);

	let mut Text = String::from_utf8(Out).unwrap_or_default();

	Text.push('\n');

	Text
}

use serde::Serialize;

use serde_json::ser::{PrettyFormatter, Serializer};

use super::Formatter;
