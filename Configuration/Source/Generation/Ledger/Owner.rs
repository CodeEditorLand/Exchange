//! # LibraryExchange::Generation::Ledger::Owner: one registry owner row
//!
//! ## Contract
//!
//! - `Struct`: one owner row of the Maintain generation registry.
//!
//! ## Limits
//!
//! - A deserialization shape only; `Generation::Fn` validates every row.

/// One owner row of the Maintain generation registry.
#[derive(Deserialize)]
pub(in crate::Generation) struct Struct {

	/// Owner name.
	pub(in crate::Generation) Name:String,

	/// Owner root relative to the Land root.
	pub(in crate::Generation) Root:String,

	/// Capabilities the owner provides.
	pub(in crate::Generation) Provides:Vec<String>,
}

use serde::Deserialize;
