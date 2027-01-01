//! # LibraryExchange::Declare::Payloads::List: one payload list field
//!
//! ## Contract
//!
//! - `Fn(<Field>, <Label>, <Operation>) -> Result<Vec<String>, String>`: parses
//!   one comma-separated payload list field.
//!
//! ## Limits
//!
//! - Refuses an empty entry, an entry with whitespace and a repeated entry.

/// Parse one comma-separated payload list field.
pub(super) fn Fn(
	Field: &str,

	Label: &str,

	Operation: &str,
) -> Result<Vec<String>, String> {
	let Field = Field.trim();

	if Field.is_empty() {
		return Ok(Vec::new());
	}

	let mut Out: Vec<String> = Vec::new();

	let mut Seen: BBTreeSet<String> = BBTreeSet::new();

	for Token in Field.split(',') {
		let Token = Token.trim();

		if Token.is_empty() {
			return Err(format!(
				"EXPORTS operation `{Operation}` has an empty {Label}"
			));
		}

		if Token.chars().any(char::is_whitespace) {
			return Err(format!(
				"EXPORTS operation `{Operation}` {Label} `{Token}` contains whitespace"
			));
		}

		if !Seen.insert(Token.to_string()) {
			return Err(format!(
				"EXPORTS operation `{Operation}` repeats {Label} `{Token}`"
			));
		}

		Out.push(Token.to_string());
	}

	Ok(Out)
}

use bbtree::unsync::BBTreeSet;
