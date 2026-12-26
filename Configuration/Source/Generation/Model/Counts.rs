//! # LibraryExchange::Generation::Model::Counts: the derived catalog counts
//!
//! ## Contract
//!
//! - `Struct`: the derived generation catalog counts.
//!
//! ## Limits
//!
//! - A data shape only; `Generation::Fn` fills it.

/// The derived generation catalog counts.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Struct {

	/// Registry owner rows.
	pub Owners:usize,

	/// Registry generator rows.
	pub Generators:usize,

	/// Output entries across every generator row.
	pub Outputs:usize,

	/// Generators in `Registered` status.
	pub Registered:usize,

	/// Generators in `Migrated` status.
	pub Migrated:usize,

	/// Generators in `Legacy` status.
	pub Legacy:usize,

	/// Generators in `Retired` status.
	pub Retired:usize,

	/// Exchange dialects owned by the registry owners.
	pub Dialects:usize,
}

use serde::Serialize;
