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

impl ReadingRow {
	/// The reading's canonical text.
	pub fn Text(&self) -> String {
		let mut Lines:Vec<String> = vec![
			format!("Proposal|{}", self.Body.Proposal),
			format!("Placement|{}", self.Body.Placement),
			format!("Checks|{}", self.Body.Checks.len()),
		];

		for (Label, Values) in [
			("Reuse", &self.Body.Reuse),
			("Overlap", &self.Body.Overlaps),
			("Conflict", &self.Body.Conflicts),
			("Additions", &self.Body.Additions),
			("Unresolved", &self.Body.Unresolved),
			("Impact", &self.Body.Impact),
		] {
			for Each in Values {
				Lines.push(format!("{Label}|{Each}"));
			}
		}

		for Each in &self.Body.Checks {
			Lines.push(format!("Check|{Each}"));
		}

		Lines.join("\n")
	}
}

use super::ReadingRow;
