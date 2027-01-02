//! # LibraryExchange::Declare::TypeScript_Reexport: read a re-exported TS default
//!
//! ## Contract
//!
//! - `Fn(<Path>, <Text>, <Name>) -> Result<Option<String>, String>`: parses the
//!   module through the shared OXC boundary, finds the
//!   `export { default as <Name> } from "<Specifier>";` re-export, loads the
//!   sibling module (`.js` resolves to `.ts`) through the same parser and
//!   returns its default string: `export default "..."` or
//!   `const Value = "..."`.
//!
//! ## Limits
//!
//! - Only a single named default re-export is resolved; parse errors and a
//!   non-string default are refused.

/// Read one re-exported default string from a decomposed TypeScript export.
pub(super) fn Fn(
	Path: &Path,

	Text: &str,

	Name: &str,
) -> Result<Option<String>, String> {
	let Read = |At: &Path, Source: &str| -> Result<Option<String>, String> {
		let Allocator = Syntactic::TypeScript::Oxc::Allocator::default();

		let Parsed = Syntactic::TypeScript::Parse::File::Fn(
			&Allocator,
			Source,
			"Export.ts",
		);

		if !Parsed.diagnostics.is_empty() {
			return Err(format!(
				"{}: {Name} TypeScript parse error: {}",
				At.display(),
				Syntactic::TypeScript::Parse::Diagnostics::Fn(&Parsed).join("; ")
			));
		}

		for Statement in &Parsed.program.body {
			let Statement::ExportDefaultDeclaration(Export) = Statement else {
				continue;
			};

			if let ExportDefaultDeclarationKind::StringLiteral(Literal) =
				&Export.declaration
			{
				return Ok(Some(
					Literal.value.as_str().unwrap_or("").to_string(),
				));
			}
		}

		for Statement in &Parsed.program.body {
			let Statement::VariableDeclaration(Decl) = Statement else {
				continue;
			};

			for Declarator in &Decl.declarations {
				let Some(ID) = Declarator.id.get_identifier_name() else {
					continue;
				};

				if ID.as_str() != "Value" {
					continue;
				}

				return match Declarator.init.as_ref() {
					Some(Expression::StringLiteral(Literal)) => Ok(Some(
						Literal.value.as_str().unwrap_or("").to_string(),
					)),

					_ => Err(format!(
						"{} is not a string literal",
						At.display()
					)),
				};
			}
		}

		Ok(None)
	};

	let Allocator = Syntactic::TypeScript::Oxc::Allocator::default();

	let Parsed = Syntactic::TypeScript::Parse::File::Fn(&Allocator, Text, "Export.ts");

	if !Parsed.diagnostics.is_empty() {
		return Err(format!(
			"{}: {Name} re-export is not a closed specifier: {}",
			Path.display(),
			Syntactic::TypeScript::Parse::Diagnostics::Fn(&Parsed).join("; ")
		));
	}

	for Statement in &Parsed.program.body {
		let Statement::ExportFromDeclaration(Export) = Statement else {
			continue;
		};

		let Matches = Export.specifiers.iter().any(|Specifier| {
			Name_Of(&Specifier.exported).as_deref() == Some(Name)
				&& Name_Of(&Specifier.local).as_deref() == Some("default")
		});

		if !Matches {
			continue;
		}

		let Some(Specifier) = Export.source.value.as_str() else {
			continue;
		};

		let Dir = Path.parent().unwrap_or(Path::new("."));

		let Module = Dir.join(Specifier);

		let Module = match Module.extension().and_then(|Each| Each.to_str()) {
			Some("js") => Module.with_extension("ts"),

			Some("jsx") => Module.with_extension("tsx"),

			Some("mjs") => Module.with_extension("mts"),

			Some("cjs") => Module.with_extension("cts"),

			_ => Module,
		};

		if !Module.is_file() {
			return Err(format!(
				"{}: re-exported module `{}` is missing",
				Path.display(),
				Module.display()
			));
		}

		let Module_Text = Hosted::File::Reads::Read::Fn(&Module)?;

		return Read(&Module, &Module_Text);
	}

	Ok(None)
}

/// The name a module export name spells.
fn Name_Of(Name: &ModuleExportName<'_>) -> Option<String> {
	match Name {
		ModuleExportName::IdentifierName(Identifier) => {
			Some(Identifier.name.as_str().to_string())
		},

		ModuleExportName::IdentifierReference(Identifier) => {
			Some(Identifier.name.as_str().to_string())
		},

		ModuleExportName::StringLiteral(Literal) => {
			Literal.value.as_str().map(str::to_string)
		},
	}
}

use std::path::Path;

use Syntactic::TypeScript::Oxc::Ast::ast::{
	ExportDefaultDeclarationKind, Expression, ModuleExportName, Statement,
};
