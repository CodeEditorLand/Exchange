//! # LibraryExchange::Declare::TypeScript_String: read a TS string constant
//!
//! ## Contract
//!
//! - `Fn(<Text>, <Name>) -> Result<Option<String>, String>`: parses one
//!   TypeScript module through the shared OXC boundary and returns the string
//!   literal initializer of the top-level `export const <Name> = "..."`; an
//!   absent constant is `None` and a present non-string initializer is refused.
//!
//! ## Limits
//!
//! - Reads only the first exported `const <Name>` declaration; a parse error is
//!   refused with the shared `Syntactic::TypeScript::Parse::Diagnostics`
//!   projection.

/// Read the string literal initializer of the top-level `export const <Name>`.
pub(super) fn Fn(Text: &str, Name: &str) -> Result<Option<String>, String> {
	let Allocator = Syntactic::TypeScript::Oxc::Allocator::default();

	let Parsed =
		Syntactic::TypeScript::Parse::File::Fn(&Allocator, Text, "Export.ts");

	if !Parsed.diagnostics.is_empty() {
		return Err(format!(
			"{Name} TypeScript parse error: {}",
			Syntactic::TypeScript::Parse::Diagnostics::Fn(&Parsed).join("; ")
		));
	}

	for Statement in &Parsed.program.body {
		let Statement::ExportDeclaration(Export) = Statement else {
			continue;
		};

		let Declaration::VariableDeclaration(Decl) = &Export.declaration
		else {
			continue;
		};

		for Declarator in &Decl.declarations {
			let Some(ID) = Declarator.id.get_identifier_name() else {
				continue;
			};

			if ID.as_str() != Name {
				continue;
			}

			return match Declarator.init.as_ref() {
				Some(Expression::StringLiteral(Literal)) => Ok(Some(
					Literal.value.as_str().unwrap_or("").to_string(),
				)),

				_ => Err(format!("{Name} is not a string literal")),
			};
		}
	}

	Ok(None)
}

use Syntactic::TypeScript::Oxc::Ast::ast::{Declaration, Expression, Statement};
