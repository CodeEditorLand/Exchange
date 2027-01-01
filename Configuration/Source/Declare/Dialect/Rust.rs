//! # LibraryExchange::Declare::Dialect::Rust: read a Rust `DIALECT` constant
//!
//! ## Contract
//!
//! - `Fn(<Path>) ->
//!   Result<Composite::Vocabulary::Dialect::Dialect::DialectDialect, String>`:
//!   reads the first `DIALECT` string literal of an `Export.rs` file, either a
//!   top-level `const DIALECT` or a `mod DIALECT` child whose
//!   `Export/DIALECT.rs` holds the nameless `const Const`.
//!
//! ## Limits
//!
//! - Reads only the first `DIALECT` constant in one file or its child module.

/// Parse one Rust `Export.rs` file's `DIALECT` constant.
pub(super) fn Fn(Path: &Path) -> Result<Model, String> {
	let File = Hosted::Code::Parse::Fn(Path).map_err(|Each| Each.join("; "))?;

	let Read = |At: &Path, Expr: &syn::Expr| -> Result<Model, String> {
		let syn::Expr::Lit(syn::ExprLit { lit: syn::Lit::Str(Text), .. }) =
			Expr
		else {
			return Err(format!(
				"{}: DIALECT is not a string literal",
				At.display()
			));
		};

		Model::Parse(&Text.value()).ok_or_else(|| {
			format!("{}: DIALECT is not a valid dialect", At.display())
		})
	};

	let mut Module = false;

	for Item in &File.items {
		match Item {
			syn::Item::Const(Each) if Each.ident == "DIALECT" => {
				return Read(Path, &Each.expr);
			},

			syn::Item::Mod(Each)
				if Each.ident == "DIALECT" && Each.content.is_none() =>
			{
				Module = true;
			},

			_ => {},
		}
	}

	if !Module {
		return Err(format!("{}: no DIALECT constant", Path.display()));
	}

	let Dir = Path.parent().unwrap_or(Path::new("."));

	let At = Dir
		.join(Path.file_stem().and_then(|Each| Each.to_str()).unwrap_or(""))
		.join("DIALECT.rs");

	if !At.is_file() {
		return Err(format!(
			"{}: DIALECT module `{}` is missing",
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

	Err(format!("{}: no DIALECT constant", At.display()))
}

use std::path::Path;

use Composite::Vocabulary::Dialect::Dialect::DialectDialect as Model;
