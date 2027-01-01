//! # LibraryExchange::Declare::Raw::ImplParse: parse the macro body
//!
//! ## Contract
//!
//! - `impl Parse for Struct`: parses `Name`, `Materials`, `Requires` and
//!   `Provides`, refusing an unknown key or a missing key.
//!
//! ## Limits
//!
//! - One trait impl; the keys are matched in declaration order.

impl Parse for DeclareRaw {
	fn parse(Input: ParseStream) -> syn::Result<Self> {
		let mut Name: Option<String> = None;

		let mut Materials: Option<Vec<Material>> = None;

		let mut Requires: Option<Vec<String>> = None;

		let mut Provides: Option<Vec<String>> = None;

		while !Input.is_empty() {
			let Key: Ident = Input.parse()?;

			Input.parse::<Token![:]>()?;

			match Key.to_string().as_str() {
				"Name" => {
					Name = Some(
						{
							let Eliminated: LitStr = Input.parse()?;

							Eliminated
						}
						.value(),
					);
				},

				"Materials" => {
					let Content;

					bracketed!(Content in Input);

					Materials = Some(
						Content
							.parse_terminated(Material_Parse::Fn, Token![,])?
							.into_iter()
							.collect(),
					);
				},

				"Requires" => {
					Requires = Some(Strings::Fn(Input)?);
				},

				"Provides" => {
					Provides = Some(Strings::Fn(Input)?);
				},

				Other => {
					return Err(syn::Error::new(
						Key.span(),
						format!("unknown Element_Assembly key `{Other}`"),
					));
				},
			}

			if Input.peek(Token![,]) {
				Input.parse::<Token![,]>()?;
			}
		}

		Ok(Self {
			Name: Name.ok_or_else(|| {
				syn::Error::new(Input.span(), "missing `Name`")
			})?,

			Materials: Materials.ok_or_else(|| {
				syn::Error::new(Input.span(), "missing `Materials`")
			})?,

			Requires: Requires.ok_or_else(|| {
				syn::Error::new(Input.span(), "missing `Requires`")
			})?,

			Provides: Provides.ok_or_else(|| {
				syn::Error::new(Input.span(), "missing `Provides`")
			})?,
		})
	}
}

use syn::{
	Ident,
	LitStr,
	Token,
	bracketed,
	parse::{Parse, ParseStream},
	spanned::Spanned,
};

use crate::Declare::Contract::Material::ContractMaterial as Material;
use super::{DeclareRaw, Material_Parse, Strings};
