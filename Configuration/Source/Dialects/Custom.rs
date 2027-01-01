//! # LibraryExchange::Dialects::Custom: custom dialects from Export files
//!
//! ## Contract
//!
//! - `Fn(Root) -> Result<Vec<CustomDialectRow>, String>`: one dialect per
//!   Element `Export.rs`/`Export.ts` declaration - under
//!   `Configuration/Source/Export.rs`,
//!   `Configuration/Source/Runtime/Export.rs`, `Source/Export.ts` or
//!   `Source/Runtime/Export.ts` - carrying the optional `EXPORTS` payloads
//!   whose operations belong to that dialect.
//!
//! ## Limits
//!
//! - No persistence; rebuilt from source on each scan.

/// Build the custom dialects declared by `Export.rs` or `Export.ts`.
pub fn Fn(Root: &Path) -> Result<Vec<CustomDialectRow>, String> {
	let mut Out: Vec<CustomDialectRow> = Vec::new();

	for Entry in Hosted::Walk::Entries::Fn(&Root.join("Element")) {
		if !Entry.is_dir() {
			continue;
		}

		let Owner = Entry
			.file_name()
			.map(|Each| Each.to_string_lossy().to_string())
			.unwrap_or_default();

		for Path in [
			Entry.join("Configuration").join("Source").join("Export.rs"),
			Entry
				.join("Configuration")
				.join("Source")
				.join("Runtime")
				.join("Export.rs"),
			Entry.join("Source").join("Export.ts"),
			Entry.join("Source").join("Runtime").join("Export.ts"),
		] {
			if !Path.is_file() {
				continue;
			}

			let Dialect = crate::Declare::Dialect::Fn(&Path)?;

			let Payloads = crate::Declare::Exports::Fn(&Path)?;

			for Payload in &Payloads {
				if !Dialect.Has(&Payload.Body.Operation) {
					return Err(format!(
						"{}: EXPORTS operation `{}` is outside dialect `{}`",
						Path.display(),
						Payload.Body.Operation,
						Dialect.Name
					));
				}
			}

			Out.push(CustomDialectRow::From_Body(
				format!("{}.{}", Owner, Dialect.Name),
				CustomDialectBody {
					Owner: Owner.clone(),

					Dialect,

					Payloads,

					Source: Path.display().to_string(),
				},
			));
		}
	}

	Out.sort_by(|Left, Right| {
		Left.Body.Dialect.Name.cmp(&Right.Body.Dialect.Name)
	});

	Ok(Out)
}

use std::path::Path;

use super::CustomDialect::{
	CustomDialectRow,
	DialectsCustomDialect as CustomDialectBody,
};
