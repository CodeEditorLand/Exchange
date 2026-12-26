//! # LibraryExchange::Declare::Raw::Strings: parse one string list
//!
//! ## Contract
//!
//! - `Fn(<ParseStream>) -> Result<Vec<String>, syn::Error>`: parses one
//!   bracketed string list.
//!
//! ## Limits
//!
//! - Comma-separated string literals only.

/// Parse one bracketed string list.
pub(super) fn Fn(Input:ParseStream) -> syn::Result<Vec<String>> {

	let Content;

	bracketed!(Content in Input);

	let Items = Content.parse_terminated(
		|Input:ParseStream| Input.parse::<LitStr>(),

		Token![,],
	)?;

	Ok(Items.into_iter().map(|Each| Each.value()).collect())
}

use syn::{LitStr, Token, bracketed, parse::ParseStream};
