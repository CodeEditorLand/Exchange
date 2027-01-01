//! # LibraryExchange::Declare::Raw::Material_Parse: parse one material tuple
//!
//! ## Contract
//!
//! - `Fn(<ParseStream>) -> Result<Material, syn::Error>`: parses one `("Name",
//!   Division, "Operation", "Input", "Output")` material tuple.
//!
//! ## Limits
//!
//! - Expects exactly five comma-separated fields.

/// Parse one material tuple.
pub(super) fn Fn(Input: ParseStream) -> syn::Result<Material> {
	let Content;

	parenthesized!(Content in Input);

	let Name: LitStr = Content.parse()?;

	Content.parse::<Token![,]>()?;

	let Division: Ident = Content.parse()?;

	Content.parse::<Token![,]>()?;

	let Operation: LitStr = Content.parse()?;

	Content.parse::<Token![,]>()?;

	let Input: LitStr = Content.parse()?;

	Content.parse::<Token![,]>()?;

	let Output: LitStr = Content.parse()?;

	Ok(Material {
		Name: Name.value(),

		Division: Division.to_string(),

		Operation: Operation.value(),

		Input: Input.value(),

		Output: Output.value(),
	})
}

use syn::{Ident, LitStr, Token, parenthesized, parse::ParseStream};

use crate::Declare::Contract::Material::ContractMaterial as Material;
