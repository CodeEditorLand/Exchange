//! # LibraryExchange::Declare::Exports: read one dialect's payload constant
//!
//! ## Contract
//!
//! - `Fn(<Path>) -> Result<Vec<Payload>, String>`: reads the optional `EXPORTS`
//!   constant and parses one payload per
//!   `operation|inputs|outputs|requires|provides` record; an absent constant is
//!   an empty list.
//!
//! ## Limits
//!
//! - Reads only the first `EXPORTS` constant in one file.

mod Rust;

mod TypeScript;

/// Parse one dialect's optional `EXPORTS` payload constant by file extension.
pub fn Fn(Path:&Path) -> Result<Vec<Payload>, String> {

	match Path.extension().and_then(|Each| Each.to_str()) {
		Some("rs") => Rust::Fn(Path),

		Some("ts" | "tsx" | "js") => TypeScript::Fn(Path),

		Other => {
			Err(format!(
				"{}: no payload parser for `{}`",

				Path.display(),

				Other.unwrap_or("")
			))
		},
	}
}

use std::path::Path;

use crate::Declare::Contract::Payload::PayloadRow as Payload;
