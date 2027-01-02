//! # LibraryExchange::Declare::Dialect::TypeScript: read a TypeScript `DIALECT`
//!
//! ## Contract
//!
//! - `Fn(<Path>) ->
//!   Result<Composite::Vocabulary::Dialect::Dialect::DialectDialect, String>`:
//!   reads the `DIALECT` constant of an `Export.ts` file, either a top-level
//!   `export const DIALECT` or a `default as DIALECT` re-export whose
//!   `Export/DIALECT.ts` holds the default string.
//!
//! ## Limits
//!
//! - Reads only the first `DIALECT` constant in one file or its child module.

/// Parse one TypeScript `Export.ts` file's `DIALECT` constant.
pub(super) fn Fn(Path: &Path) -> Result<Model, String> {
	let Text = Hosted::File::Reads::Read::Fn(Path)?;

	let Raw = match TypeScript_String::Fn(&Text, "DIALECT")? {
		Some(Raw) => Raw,

		None => {
			match TypeScript_Reexport::Fn(Path, &Text, "DIALECT")? {
				Some(Raw) => Raw,

				None => {
					return Err(format!(
						"{}: no DIALECT constant",
						Path.display()
					));
				},
			}
		},
	};

	Model::Parse(&Raw).ok_or_else(|| {
		format!("{}: DIALECT is not a valid dialect", Path.display())
	})
}

use std::path::Path;

use Composite::Vocabulary::Dialect::Dialect::DialectDialect as Model;

use crate::Declare::{TypeScript_Reexport, TypeScript_String};
