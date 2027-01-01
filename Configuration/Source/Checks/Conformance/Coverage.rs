//! # LibraryExchange::Checks::Conformance::Coverage: check coverage
//!
//! ## Contract
//!
//! - `Fn(Dialects, Exports) -> Result<(), String>`: every dialect has four
//!   compatibility checks and every export has a conformance check.
//!
//! ## Limits
//!
//! - Reports the first missing coverage; it does not list all misses.

/// Check that the generated checks cover every dialect and export.
pub fn Fn(Dialects: &[Dialect], Exports: &[Export]) -> Result<(), String> {
	let Checks = Dialect_Compatibility::Fn(Dialects);

	if Checks.len() != Dialects.len() * 4 {
		return Err(format!(
			"compatibility checks: {} for {} dialects",
			Checks.len(),
			Dialects.len()
		));
	}

	for Each in Dialects {
		let Count = Checks
			.iter()
			.filter(|Check| Check.Body.Dialect == Each.Name)
			.count();

		if Count != 4 {
			return Err(format!(
				"dialect `{}` has {Count} compatibility checks, expected 4",
				Each.Name
			));
		}
	}

	let Conformance = Export_Conformance::Fn(Exports);

	if Conformance.len() != Exports.len() {
		return Err(format!(
			"conformance checks: {} for {} exports",
			Conformance.len(),
			Exports.len()
		));
	}

	for Each in Exports {
		if !Conformance.iter().any(|Check| Check.Body.ID == Each.ID) {
			return Err(format!(
				"export `{}` has no conformance check",
				Each.ID
			));
		}
	}

	Ok(())
}

use Composite::Vocabulary::{
	Dialect::Dialect::DialectDialect as Dialect,
	Export::Export::ExportExport as Export,
};

use super::{super::Compatibility::Dialect_Compatibility, Export_Conformance};
