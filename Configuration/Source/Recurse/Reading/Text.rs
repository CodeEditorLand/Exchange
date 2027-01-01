//! # LibraryExchange::Recurse::Reading::Text: canonical reading text
//!
//! ## Contract
//!
//! - `Fn(&ReadingRow) -> String`: the reading's canonical text, one line per field
//!   and check.
//!
//! ## Limits
//!
//! - Deterministic; it does not include the digest.

/// The reading's canonical text.
pub fn Fn(Reading:&ReadingRow) -> String {

	let mut Lines:Vec<String> = vec![
		format!("Proposal|{}", Reading.Body.Proposal),

		format!("Placement|{}", Reading.Body.Placement),

		format!("Checks|{}", Reading.Body.Checks.len()),
	];

	for (Label, Values) in [
		("Reuse", &Reading.Body.Reuse),

		("Overlap", &Reading.Body.Overlaps),

		("Conflict", &Reading.Body.Conflicts),

		("Additions", &Reading.Body.Additions),

		("Unresolved", &Reading.Body.Unresolved),

		("Impact", &Reading.Body.Impact),
	] {
		for Each in Values {
			Lines.push(format!("{Label}|{Each}"));
		}
	}

	for Each in &Reading.Body.Checks {
		Lines.push(format!("Check|{Each}"));
	}

	Lines.join("\n")
}

use super::ReadingRow;
