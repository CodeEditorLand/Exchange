//! # LibraryExchange::Declare::Nodes: read an Atlas nodes constant
//!
//! ## Contract
//!
//! - `Fn(<Path>) -> Result<Option<String>, String>`: reads the optional `NODES`
//!   constant of an `AtlasNodes.rs`/`.ts` file.
//!
//! ## Limits
//!
//! - Reads only the first `NODES` constant in one file.

/// Read the optional `NODES` constant of an `AtlasNodes.rs`/`.ts` file.
pub fn Fn(Path: &Path) -> Result<Option<String>, String> {
	match Path.extension().and_then(|Each| Each.to_str()) {
		Some("rs") => {
			let Text = Hosted::File::Reads::Read::Fn(Path)?;

			Ok(Hosted::Code::Const::Fn(&Text, "NODES"))
		},

		Some("ts" | "tsx" | "js") => {
			let Text = Hosted::File::Reads::Read::Fn(Path)?;

			TypeScript_String::Fn(&Text, "NODES")
		},

		Other => {
			Err(format!(
				"{}: no Atlas node parser for `{}`",
				Path.display(),
				Other.unwrap_or("")
			))
		},
	}
}

use std::path::Path;

use crate::Declare::TypeScript_String;
