//! # LibraryExchange::Catalog::Model::Element_Row: one Element summary
//!
//! ## Contract
//!
//! - `Struct`: one Element's assembly summary.
//!
//! ## Limits
//!
//! - A data shape only; `Catalog::Fn` fills it.

/// One Element's assembly summary.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Struct {

	/// Element name.
	pub Element:String,

	/// The Element's assembly dialect.
	pub Dialect:String,

	/// Declaration site relative to the Land root.
	pub Source:String,

	/// Requirement keys the assembly declares.
	pub Requires:Vec<String>,

	/// One row per `Provides` key.
	pub Capabilities:Vec<Capability_Row>,

	/// One row per material.
	pub Materials:Vec<crate::Declare::Contract::Material::Struct>,
}

use super::Capability_Row::Struct as Capability_Row;
