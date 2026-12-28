//! # LibraryExchange::Catalog::Model::Custom_Row: one custom dialect summary
//!
//! ## Contract
//!
//! - `Struct`: one custom dialect summary.
//!
//! ## Limits
//!
//! - A data shape only; `Catalog::Fn` fills it.

/// One custom dialect summary.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Struct {

	/// Owning Element name.
	pub Owner:String,

	/// The declared dialect.
	pub Dialect:String,

	/// The declared dialect version.
	pub Version:String,

	/// Declaration site relative to the Land root.
	pub Source:String,

	/// Operations the dialect declares, in declaration order.
	#[serde(serialize_with = "crate::Catalog::Layout::Inline_Strings::Fn")]
	pub Operations:Vec<String>,

	/// One projected payload row per operation.
	#[serde(serialize_with = "crate::Catalog::Layout::Inline_Rows::Fn")]
	pub Exports:Vec<Payload>,
}

use serde::Serialize;

use crate::Declare::Contract::Payload::Struct as Payload;
