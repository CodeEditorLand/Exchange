//! # LibraryExchange::Generation::Model::Owner_Row: one generation owner row
//!
//! ## Contract
//!
//! - `Struct`: one generation owner row derived from the registry and the
//!   Exchange scan.
//!
//! ## Limits
//!
//! - A data shape only; `Generation::Fn` fills it.

/// One generation owner row derived from the registry and the Exchange scan.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Struct {

	/// Owner name (`Maintain`, `Water`, `Exchange`, `Common`).
	pub Name:String,

	/// Owner root relative to the Land root (`Element/<Name>`).
	pub Root:String,

	/// Capabilities the owner provides.
	#[serde(serialize_with = "crate::Catalog::Layout::Inline_Strings::Fn")]
	pub Provides:Vec<String>,

	/// Dialects Exchange scans for this owner, sorted.
	#[serde(serialize_with = "crate::Catalog::Layout::Inline_Strings::Fn")]
	pub Dialects:Vec<String>,

	/// Number of registry generator rows this owner declares.
	pub Generators:usize,
}

use serde::Serialize;
