//! # LibraryExchange::Checks::Conformance::Export_Conformance: one per export
//!
//! ## Contract
//!
//! - `Fn(Exports) -> Vec<Conformance_Check::Struct>`: one check per export
//!   carrying its id, dialect and operation.
//!
//! ## Limits
//!
//! - Generated in memory; no test file is written.

use Composite::Vocabulary::Export::Export::Struct as Export;

use super::Conformance_Check::Struct as Conformance_Check;

/// Generate one conformance check per export.
pub fn Fn(Exports:&[Export]) -> Vec<Conformance_Check> {
	Exports
		.iter()
		.map(|Each| {
			Conformance_Check {
				ID:Each.ID.clone(),

				Dialect:Each.Dialect.clone(),

				Operation:Each.Operation.clone(),
			}
		})
		.collect()
}
