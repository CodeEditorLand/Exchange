//! # LibraryExchange::Declare::Contract::Declaration: one assembly declaration
//!
//! ## Contract
//!
//! - `Struct`: one Element assembly declaration (`Element`, `Materials`,
//!   `Requires`, `Provides`, `Source`).
//!
//! ## Limits
//!
//! - A data shape only; `Declare::Fn` fills it.

/// One Element assembly declaration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Struct {

	/// Element name.
	pub Element:String,

	/// Materials the Element implements.
	pub Materials:Vec<Material>,

	/// Provider keys the Element requires.
	pub Requires:Vec<String>,

	/// Provider keys the Element provides.
	pub Provides:Vec<String>,

	/// The declaration site.
	pub Source:String,
}

use super::Material::Struct as Material;
