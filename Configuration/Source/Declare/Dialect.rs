//! # LibraryExchange::Declare::Dialect: read one dialect declaration
//!
//! ## Contract
//!
//! - `Fn(<Path>) ->
//!   Result<Composite::Vocabulary::Dialect::Dialect::DialectDialect, String>`:
//!   reads one `Export.rs` or `Export.ts` `DIALECT` constant.
//!
//! ## Limits
//!
//! - Reads only the first `DIALECT` constant in one file.

mod Rust;

mod TypeScript;

/// Parse one dialect declaration by file extension.
pub fn Fn(Path: &Path) -> Result<Model, String> {
	match Path.extension().and_then(|Each| Each.to_str()) {
		Some("rs") => Rust::Fn(Path),

		Some("ts" | "tsx" | "js") => TypeScript::Fn(Path),

		Other => {
			Err(format!(
				"{}: no dialect parser for `{}`",
				Path.display(),
				Other.unwrap_or("")
			))
		},
	}
}

use std::path::Path;

use Composite::Vocabulary::Dialect::Dialect::DialectDialect as Model;
