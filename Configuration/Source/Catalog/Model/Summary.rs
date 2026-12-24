//! # LibraryExchange::Catalog::Model::Summary: the whole catalog summary
//!
//! ## Contract
//!
//! - `Struct`: the whole Exchange catalog summary.
//!
//! ## Limits
//!
//! - A data shape only; `Catalog::Fn` fills it.

use serde::Serialize;

use super::Counts::Struct as Counts;
use super::Custom_Row::Struct as Custom_Row;
use super::Element_Row::Struct as Element_Row;

/// The whole Exchange catalog summary.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Struct {
	/// The pinned counts.
	pub Counts:Counts,

	/// Distinct unresolved requirement keys, sorted.
	#[serde(serialize_with = "crate::Catalog::Layout::Inline_Strings::Fn")]
	pub Unresolved_Keys:Vec<String>,

	/// One row per Element assembly, sorted by Element.
	pub Elements:Vec<Element_Row>,

	/// One row per custom dialect, sorted by dialect name.
	pub Custom:Vec<Custom_Row>,
}
