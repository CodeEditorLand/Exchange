//! # LibraryExchange::Declare::Payloads: parse the compact `EXPORTS` grammar
//!
//! ## Contract
//!
//! - `Fn(<Text>) -> Result<Vec<PayloadRow>, String>`: records are separated by
//!   `;`; each record has five `|` fields:
//!   `operation|inputs|outputs|requires|provides`; lists are comma-separated.
//!
//! ## Limits
//!
//! - Refuses an empty record, an empty operation, an operation with whitespace
//!   or a comma, a repeated operation, an empty list entry or a repeated list
//!   entry.

mod List;

/// Parse the compact `EXPORTS` grammar.
pub(super) fn Fn(Text: &str) -> Result<Vec<PayloadRow>, String> {
	let Text = Text.trim();

	if Text.is_empty() {
		return Ok(Vec::new());
	}

	let mut Out: Vec<PayloadRow> = Vec::new();

	let mut Seen: BBTreeSet<String> = BBTreeSet::new();

	for Record in Text.split(';') {
		let Record = Record.trim();

		if Record.is_empty() {
			return Err(String::from("EXPORTS has an empty record"));
		}

		let Fields: Vec<&str> = Record.split('|').collect();

		if Fields.len() != 5 {
			return Err(format!(
				"EXPORTS record `{Record}` must have five fields `operation|inputs|outputs|requires|provides`"
			));
		}

		let Operation = Fields[0].trim();

		if Operation.is_empty() {
			return Err(String::from("EXPORTS has an empty operation"));
		}

		if Operation.chars().any(char::is_whitespace) || Operation.contains(',')
		{
			return Err(format!(
				"EXPORTS operation `{Operation}` contains whitespace or a comma"
			));
		}

		if !Seen.insert(Operation.to_string()) {
			return Err(format!("EXPORTS repeats operation `{Operation}`"));
		}

		Out.push(PayloadRow::From_Body(
			Operation.to_string(),
			Payload {
				Operation: Operation.to_string(),

				Inputs: List::Fn(Fields[1], "input", Operation)?,

				Outputs: List::Fn(Fields[2], "output", Operation)?,

				Requires: List::Fn(Fields[3], "requirement", Operation)?,

				Provides: List::Fn(Fields[4], "provider", Operation)?,
			},
		));
	}

	Ok(Out)
}

use bbtree::unsync::BBTreeSet;

use crate::Declare::Contract::Payload::{
	ContractPayload as Payload,
	PayloadRow,
};
