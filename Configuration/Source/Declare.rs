//! # LibraryExchange::Declare: parse one Element's `Element_Assembly!` source
//!
//! ## Contract
//!
//! - `Fn(<Path>) -> Result<Contract::Declaration::DeclarationRow, String>`:
//!   reads one `Assembly.rs`, finds the `Element_Assembly!` macro invocation
//!   and returns its `Name`, `Materials`, `Requires` and `Provides` with the
//!   source path.
//! - `Dialect::Fn(<Path>) ->
//!   Result<Composite::Vocabulary::Dialect::Dialect::DialectDialect, String>`: reads
//!   one `Export.rs` or `Export.ts` `DIALECT` constant.
//! - `Exports::Fn(<Path>) -> Result<Vec<Contract::Payload::PayloadRow>,
//!   String>`: reads the optional `EXPORTS` constant and parses one payload per
//!   `operation|inputs|outputs|requires|provides` record; an absent constant is
//!   an empty list.
//! - `MUST` refuse a file with no `Element_Assembly!` invocation, an unknown
//!   key, or a material tuple that does not have five fields.
//! - `MUST` refuse a malformed `EXPORTS` record, a duplicate operation or a
//!   duplicate list entry.
//! - `MUST NOT` compile or import the Element's crate; the declaration is read
//!   as source.
//!
//! ## Limits
//!
//! - Reads only the first `Element_Assembly!` invocation in one file.
//! - Reads only the first `DIALECT` and `EXPORTS` constants in one file.
//! - Does not resolve Division identifiers through
//!   `Composite::Vocabulary::Catalogue`.
//! - `Contract::Material::MaterialRow` and `Contract::Payload::PayloadRow` are
//!   the owner rows reused by `Catalog::Fn`; the typed catalog summary is
//!   consumed in memory and no JSON projection is rendered.
//!
//! Schema index: this file holds `Declare::Fn` and declares its children.

pub mod Contract;

pub mod Dialect;

pub mod Exports;

pub mod Nodes;

mod Payloads;

mod Raw;

mod TypeScript_Reexport;

mod TypeScript_String;

/// Parse one `Assembly.rs` file.
pub fn Fn(Path: &Path) -> Result<DeclarationRow, String> {

	let File = Hosted::Code::Parse::Fn(Path).map_err(|Each| Each.join("; "))?;

	for Item in File.items {
		let syn::Item::Macro(Each) = Item else {
			continue;
		};

		if Each
			.mac
			.path
			.segments
			.last()
			.map(|Each| Each.ident.to_string())
			.as_deref()

			!= Some("Element_Assembly")

		{
			continue;
		}

		let Parsed = syn::parse2::<Raw::DeclareRaw>(Each.mac.tokens.clone())
			.map_err(|Error| format!("{}: {Error}", Path.display()))?;

		return Ok(DeclarationRow::From_Body(
			Parsed.Name.clone(),

			Declaration {
				Element: Parsed.Name,

				Materials: Parsed
					.Materials
					.into_iter()
					.map(|Each| MaterialRow::From_Body(Each.Name.clone(), Each))
					.collect(),

				Requires: Parsed.Requires,

				Provides: Parsed.Provides,

				Source: Path.display().to_string(),
			},
		));
	}

	Err(format!("{}: no Element_Assembly! declaration", Path.display()))
}

use std::path::Path;

use crate::Declare::Contract::{
	Declaration::{ContractDeclaration as Declaration, DeclarationRow},
	Material::MaterialRow,
};
