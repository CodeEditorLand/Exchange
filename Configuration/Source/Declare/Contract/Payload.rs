//! # LibraryExchange::Declare::Contract::Payload: one operation payload
//!
//! ## Contract
//!
//! - `Struct`: one operation's payload contract declared by an `EXPORTS`
//!   constant.
//!
//! ## Limits
//!
//! - A data shape only; `Declare::Exports::Fn` fills it.

/// One operation's payload contract declared by an `EXPORTS` constant.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Struct {

	/// Dialect operation this payload belongs to.
	pub Operation:String,

	/// Accepted input kinds.
	pub Inputs:Vec<String>,

	/// Emitted output kinds.
	pub Outputs:Vec<String>,

	/// Capabilities required from other owners.
	pub Requires:Vec<String>,

	/// Capabilities provided to other owners.
	pub Provides:Vec<String>,
}

use serde::Serialize;
