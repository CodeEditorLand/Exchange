//! # LibraryExchange::Recurse::Reading::Text: canonical reading text
//!
//! ## Contract
//!
//! - `Fn(&Struct) -> String`: the reading's canonical text, one line per field
//!   and check.
//!
//! ## Limits
//!
//! - Deterministic; it does not include the digest.

impl Struct {

	/// The reading's canonical text.
	pub fn Text(&self) -> String {
		let mut Lines:Vec<String> = vec![
			format!("Proposal|{}", self.Proposal),

			format!("Placement|{}", self.Placement),

			format!("Checks|{}", self.Checks.len()),
		];

		for (Label, Values) in [
			("Reuse", &self.Reuse),

			("Overlap", &self.Overlaps),

			("Conflict", &self.Conflicts),

			("Additions", &self.Additions),

			("Unresolved", &self.Unresolved),

			("Impact", &self.Impact),
		] {
			for Each in Values {
				Lines.push(format!("{Label}|{Each}"));
			}
		}

		for Each in &self.Checks {
			Lines.push(format!("Check|{Each}"));
		}

		Lines.join("\n")
	}
}

use super::Struct;
