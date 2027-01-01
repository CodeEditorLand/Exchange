//! # LibraryExchange::Checks::Conformance::Export_Conformance: one per export
//!
//! ## Contract
//!
//! - `Fn(Exports) -> Vec<Conformance_Check::ConformanceCheckRow>`: one check
//!   per export carrying its id, dialect and operation.
//!
//! ## Limits
//!
//! - Generated in memory; no test file is written.

/// Generate one conformance check per export.
pub fn Fn(Exports: &[Export]) -> Vec<ConformanceCheckRow> {
	Exports
		.iter()
		.map(|Each| {
			ConformanceCheckRow::From_Body(
				Each.ID.clone(),
				Conformance_Check {
					ID: Each.ID.clone(),

					Dialect: Each.Dialect.clone(),

					Operation: Each.Operation.clone(),
				},
			)
		})
		.collect()
}

use Composite::Vocabulary::Export::Export::ExportExport as Export;

use super::Conformance_Check::{
	ConformanceCheckRow,
	ConformanceConformance_Check as Conformance_Check,
};
