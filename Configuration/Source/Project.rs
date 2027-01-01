//! # LibraryExchange::Project: project declarations into export records
//!
//! ## Contract
//!
//! - `Fn(<Declarations>, <Root>) -> Result<Vec<Export>, String>`: each
//!   `Provides` key becomes one `capability` operation of the Element's
//!   assembly dialect; each material becomes one `material` operation; each
//!   operation of a custom `Export.rs`/`Export.ts` dialect becomes one
//!   operation record with schema `Composite/Dialect` and the payload declared
//!   by its optional `EXPORTS` constant (empty lists when not declared); the
//!   result is sorted by `ID`, has unique ids and is checked against the
//!   dialect catalog.
//! - `Version::Const`: the version the first projection stamps on assembly
//!   records.
//! - `MUST` key every record `Element/Name` so materials with the same name in
//!   different Elements stay distinct.
//! - `MUST` return records that pass
//!   `Composite::Vocabulary::Export::Export::ExportExport::Check` and
//!   `Dialects::Check::Fn`; a projected record that fails its own shape check
//!   is refused before the dialect check runs.
//!
//! ## Limits
//!
//! - Custom dialect payloads are declared in source only; an operation without
//!   an `EXPORTS` record still projects with empty lists.
//! - Resolution and persistence belong to `Resolve` and `Publish`.

/// Project declarations and custom dialects into export records.
pub fn Fn(
	Declarations: &[Declaration],

	Root: &Path,
) -> Result<Vec<Export>, String> {

	let Dialects = crate::Dialects::All::Fn(Declarations, Root)?;

	let mut Out: Vec<Export> = Vec::new();

	for Each in Declarations {
		let Dialect = crate::Dialects::Name::Fn(&Each.Body.Element);

		let Requires: Vec<&str> =
			Each.Body.Requires.iter().map(String::as_str).collect();

		for Key in &Each.Body.Provides {
			Out.push(Export::New(
				&format!("{}/{}", Each.Body.Element, Key),

				&Each.Body.Element,

				&Dialect,

				Operation::Enum::Capability.As_Str(),

				"Composite/Assembly",

				Version::Const,

				&[],

				&[],

				&Requires,

				&[Key.as_str()],

				&Each.Body.Source,
			));
		}

		for Material in &Each.Body.Materials {
			Out.push(Export::New(
				&format!("{}/{}", Each.Body.Element, Material.Body.Name),

				&Each.Body.Element,

				&Dialect,

				Operation::Enum::Material.As_Str(),

				&format!(
					"{}/{}",

					Material.Body.Division, Material.Body.Operation
				),

				Version::Const,

				&[Material.Body.Input.as_str()],

				&[Material.Body.Output.as_str()],

				&[],

				&[],

				&Each.Body.Source,
			));
		}
	}

	for Each in crate::Dialects::Custom::Fn(Root)? {
		for Operation in &Each.Body.Dialect.Operations {
			let Payload = Each
				.Body
				.Payloads
				.iter()
				.find(|Each| &Each.Body.Operation == Operation);

			let Inputs: Vec<&str> = Payload
				.map(|Each| {
					Each.Body.Inputs.iter().map(String::as_str).collect()
				})
				.unwrap_or_default();

			let Outputs: Vec<&str> = Payload
				.map(|Each| {
					Each.Body.Outputs.iter().map(String::as_str).collect()
				})
				.unwrap_or_default();

			let Requires: Vec<&str> = Payload
				.map(|Each| {
					Each.Body.Requires.iter().map(String::as_str).collect()
				})
				.unwrap_or_default();

			let Provides: Vec<&str> = Payload
				.map(|Each| {
					Each.Body.Provides.iter().map(String::as_str).collect()
				})
				.unwrap_or_default();

			Out.push(Export::New(
				&format!("{}/{}", Each.Body.Owner, Operation),

				&Each.Body.Owner,

				&Each.Body.Dialect.Name,

				Operation,

				"Composite/Dialect",

				&Each.Body.Dialect.Version,

				&Inputs,

				&Outputs,

				&Requires,

				&Provides,

				&Each.Body.Source,
			));
		}
	}

	Out.sort_by(|Left, Right| Left.ID.cmp(&Right.ID));

	let mut Seen: BBTreeSet<String> = BBTreeSet::new();

	for Each in &Out {
		if !Seen.insert(Each.ID.clone()) {
			return Err(format!("export id `{}` is declared twice", Each.ID));
		}
	}

	for Each in &Out {
		Each.Check()?;
	}

	crate::Dialects::Check::Fn(&Out, &Dialects)?;

	Ok(Out)
}

pub mod Version;

use std::path::Path;

use bbtree::unsync::BBTreeSet;

use Composite::Vocabulary::Export::Export::ExportExport as Export;

use Composite::Vocabulary::Dialect::Operation::DialectOperation as Operation;

use crate::Declare::Contract::Declaration::DeclarationRow as Declaration;
