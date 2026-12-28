//! # LibraryExchange::Declare::Contract::Material: one material tuple
//!
//! ## Contract
//!
//! - `Struct`: one material tuple of an Element assembly (`Name`, `Division`,
//!   `Operation`, `Input`, `Output`).
//!
//! ## Limits
//!
//! - A data shape only; `Declare::Fn` fills it.

/// One material tuple of an Element assembly.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Struct {

	/// Material name.
	pub Name:String,

	/// Composite Division name.
	pub Division:String,

	/// Composite Operation name.
	pub Operation:String,

	/// Accepted input kind.
	pub Input:String,

	/// Emitted output kind.
	pub Output:String,
}

use serde::Serialize;
