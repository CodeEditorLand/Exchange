//! # LibraryExchange::Dialects::Check: check exports against the catalog
//!
//! ## Contract
//!
//! - `Fn(Exports, Dialects) -> Result<(), String>`: every export names a known
//!   dialect and an operation that dialect declares; every dialect descriptor
//!   passes `Composite::Vocabulary::Dialect::Dialect::Struct::Check`.
//!
//! ## Limits
//!
//! - Checks only; it does not build the catalog.

/// Check every export against the dialect catalog.
pub fn Fn(
	Exports:&[Export],

	Dialects:&[Dialect],
) -> Result<(), String> {
	for Each in Dialects {
		Each.Check()?;
	}

	for Each in Exports {
		let Some(Found) = Dialects.iter().find(|One| One.Name == Each.Dialect)
		else {
			return Err(format!(
				"export `{}` names unknown dialect `{}`",
				Each.ID, Each.Dialect
			));
		};

		if !Found.Has(&Each.Operation) {
			return Err(format!(
				"export `{}` names operation `{}` outside dialect `{}`",
				Each.ID, Each.Operation, Each.Dialect
			));
		}
	}

	Ok(())
}

use Composite::Vocabulary::Dialect::Dialect::Struct as Dialect;
use Composite::Vocabulary::Export::Export::Struct as Export;
