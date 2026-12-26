//! # LibraryExchange::Catalog::Model::Capability_Row: one capability row
//!
//! ## Contract
//!
//! - `Struct`: one capability row of an Element assembly (`Key`, `Requires`).
//!
//! ## Limits
//!
//! - A data shape only; `Catalog::Fn` fills it.

/// One capability row of an Element assembly.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Struct {

	/// Provided capability key.
	pub Key:String,

	/// Requirement keys the capability export carries.
	#[serde(serialize_with = "crate::Catalog::Layout::Inline_Strings::Fn")]
	pub Requires:Vec<String>,
}

use serde::Serialize;
