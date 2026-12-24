//! # LibraryExchange::Declare::Exports::Rust: read a Rust `EXPORTS` constant
//!
//! ## Contract
//!
//! - `Fn(<Path>) -> Result<Vec<Payload>, String>`: reads the optional `EXPORTS`
//!   string literal of an `Export.rs` file, either a top-level
//!   `const EXPORTS` or a `mod EXPORTS` child whose `Export/EXPORTS.rs` holds
//!   the nameless `const Const`; an absent constant is an empty list.
//!
//! ## Limits
//!
//! - Reads only the first `EXPORTS` constant in one file or its child module.

/// Parse one Rust `Export.rs` file's optional `EXPORTS` constant.
pub(super) fn Fn(Path:&Path) -> Result<Vec<Payload>, String> {
	let File = Hosted::Code::Parse::Fn(Path).map_err(|Each| Each.join("; "))?;

	let Read = |At:&Path, Expr:&syn::Expr| -> Result<Vec<Payload>, String> {
		let syn::Expr::Lit(syn::ExprLit { lit: syn::Lit::Str(Text), .. }) =
			Expr
		else {
			return Err(format!(
				"{}: EXPORTS is not a string literal",
				At.display()
			));
		};

		Payloads::Fn(&Text.value())
			.map_err(|Error| format!("{}: {Error}", At.display()))
	};

	let mut Module = false;

	for Item in &File.items {
		match Item {
			syn::Item::Const(Each) if Each.ident == "EXPORTS" => {
				return Read(Path, &Each.expr);
			},

			syn::Item::Mod(Each)
				if Each.ident == "EXPORTS" && Each.content.is_none() =>
			{
				Module = true;
			},

			_ => {},
		}
	}

	if !Module {
		return Ok(Vec::new());
	}

	let Dir = Path.parent().unwrap_or(Path::new("."));

	let Stem = Path.file_stem().and_then(|Each| Each.to_str()).unwrap_or("");

	let At = Dir.join(Stem).join("EXPORTS.rs");

	if !At.is_file() {
		return Err(format!(
			"{}: EXPORTS module `{}` is missing",
			Path.display(),
			At.display()
		));
	}

	let Module_File =
		Hosted::Code::Parse::Fn(&At).map_err(|Each| Each.join("; "))?;

	for Item in &Module_File.items {
		let syn::Item::Const(Each) = Item else {
			continue;
		};

		if Each.ident != "Const" {
			continue;
		}

		return Read(&At, &Each.expr);
	}

	Ok(Vec::new())
}

use std::path::Path;

use crate::Declare::Contract::Payload::Struct as Payload;

use crate::Declare::Payloads;
