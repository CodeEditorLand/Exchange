//! # LibraryExchange::Catalog::Model::Summary: the whole catalog summary
//!
//! ## Contract
//!
//! - `Struct`: the whole Exchange catalog summary.
//!
//! ## Limits
//!
//! - A data shape only; `Catalog::Fn` fills it.

/// The whole Exchange catalog summary.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Struct {

	/// The counts derived from the rows.
	pub Counts:Counts,

	/// Distinct unresolved requirement keys, sorted.
	pub Unresolved_Keys:Vec<String>,

	/// One row per Element assembly, sorted by Element.
	pub Elements:Vec<Element_Row>,

	/// One row per custom dialect, sorted by dialect name.
	pub Custom:Vec<Custom_Row>,
}

use super::{
	Counts::Struct as Counts,
	Custom_Row::Struct as Custom_Row,
	Element_Row::Struct as Element_Row,
};
