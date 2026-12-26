//! # LibraryExchange::Generation::Ledger: the Maintain registry read as data
//!
//! ## Contract
//!
//! - `Struct`: the `Land.Generation/1` registry document (`Schema`, `Owners`,
//!   `Generators`, `Overlaps`).
//!
//! ## Limits
//!
//! - A deserialization shape only; `Generation::Fn` validates every row.

pub(super) mod Owner;

pub(super) mod Row;

/// The Maintain generation registry document, read as data.
#[derive(Deserialize)]
pub(super) struct Struct {

	/// Ledger schema (`Land.Generation/1`).
	pub(super) Schema:String,

	/// The owner rows.
	pub(super) Owners:Vec<Owner::Struct>,

	/// The generator rows.
	pub(super) Generators:Vec<Row::Struct>,

	/// Output paths whose duplicate producer is allowlisted.
	#[serde(default)]
	pub(super) Overlaps:Vec<String>,
}

use serde::Deserialize;
