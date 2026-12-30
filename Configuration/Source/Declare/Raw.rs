//! # LibraryExchange::Declare::Raw: the unvalidated macro body
//!
//! ## Contract
//!
//! - `Struct`: the `Element_Assembly!` body before validation (`Name`,
//!   `Materials`, `Requires`, `Provides`).
//!
//! ## Limits
//!
//! - A parse shape only; `Declare::Fn` validates and converts it.

mod ImplParse;

mod Material_Parse;

mod Strings;

/// The macro body before validation.
pub(super) struct Struct {

	pub(super) Name:String,

	pub(super) Materials:Vec<Material>,

	pub(super) Requires:Vec<String>,

	pub(super) Provides:Vec<String>,
}

use crate::Declare::Contract::Material::Struct as Material;
