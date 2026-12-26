//! # LibraryExchange::Generation::Ledger::Row: one registry generator row
//!
//! ## Contract
//!
//! - `Struct`: one generator row of the Maintain generation registry.
//!
//! ## Limits
//!
//! - A deserialization shape only; `Generation::Fn` validates every row.

/// One generator row of the Maintain generation registry.
#[derive(Deserialize)]
pub(in crate::Generation) struct Struct {

	/// Stable generator id.
	pub(in crate::Generation) ID:String,

	/// Owning owner name.
	pub(in crate::Generation) Owner:String,

	/// Provenance producer.
	pub(in crate::Generation) Producer:String,

	/// Generator source relative to the Land root.
	pub(in crate::Generation) Source:String,

	/// Migration status.
	pub(in crate::Generation) Status:String,

	/// Generated outputs.
	pub(in crate::Generation) Outputs:Vec<String>,
}

use serde::Deserialize;
