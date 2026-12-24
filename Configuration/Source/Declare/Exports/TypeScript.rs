//! # LibraryExchange::Declare::Exports::TypeScript: read a TS `EXPORTS`
//!
//! ## Contract
//!
//! - `Fn(<Path>) -> Result<Vec<Payload>, String>`: reads the optional `EXPORTS`
//!   constant of an `Export.ts` file, either a top-level `export const EXPORTS`
//!   or a `default as EXPORTS` re-export whose `Export/EXPORTS.ts` holds the
//!   default string; an absent constant is an empty list.
//!
//! ## Limits
//!
//! - Reads only the first `EXPORTS` constant in one file or its child module.

/// Parse one TypeScript `Export.ts` file's optional `EXPORTS` constant.
pub(super) fn Fn(Path:&Path) -> Result<Vec<Payload>, String> {
	let Text = Hosted::File::Read::Fn(Path)?;

	let Raw = match TypeScript_String::Fn(&Text, "EXPORTS")? {
		Some(Raw) => Raw,

		None => match TypeScript_Reexport::Fn(Path, &Text, "EXPORTS")? {
			Some(Raw) => Raw,

			None => return Ok(Vec::new()),
		},
	};

	Payloads::Fn(&Raw).map_err(|Error| format!("{}: {Error}", Path.display()))
}

use std::path::Path;

use crate::Declare::Contract::Payload::Struct as Payload;

use crate::Declare::Payloads;

use crate::Declare::TypeScript_Reexport;

use crate::Declare::TypeScript_String;
