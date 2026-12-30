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
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Struct {

	/// Provided capability key.
	pub Key:String,

	/// Requirement keys the capability export carries.
	pub Requires:Vec<String>,
}
