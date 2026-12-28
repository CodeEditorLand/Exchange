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
//!   `Composite::Vocabulary::Export::Export::Struct::Check` and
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
	Declarations:&[Declaration],

	Root:&Path,
) -> Result<Vec<Export>, String> {

	let Dialects = crate::Dialects::All::Fn(Declarations, Root)?;

	let mut Out:Vec<Export> = Vec::new();

	for Each in Declarations {
		let Dialect = crate::Dialects::Name::Fn(&Each.Element);

		let Requires:Vec<&str> =
			Each.Requires.iter().map(String::as_str).collect();

		for Key in &Each.Provides {
			Out.push(Export::New(
				&format!("{}/{}", Each.Element, Key),

				&Each.Element,

				&Dialect,

				"capability",

				"Composite/Assembly",

				Version::Const,

				&[],

				&[],

				&Requires,

				&[Key.as_str()],

				&Each.Source,
			));
		}

		for Material in &Each.Materials {
			Out.push(Export::New(
				&format!("{}/{}", Each.Element, Material.Name),

				&Each.Element,

				&Dialect,

				"material",

				&format!("{}/{}", Material.Division, Material.Operation),

				Version::Const,

				&[Material.Input.as_str()],

				&[Material.Output.as_str()],

				&[],

				&[],

				&Each.Source,
			));
		}
	}

	for Each in crate::Dialects::Custom::Fn(Root)? {
		for Operation in &Each.Dialect.Operations {
			let Payload =
				Each.Payloads.iter().find(|Each| &Each.Operation == Operation);

			let Inputs:Vec<&str> = Payload
				.map(|Each| Each.Inputs.iter().map(String::as_str).collect())
				.unwrap_or_default();

			let Outputs:Vec<&str> = Payload
				.map(|Each| Each.Outputs.iter().map(String::as_str).collect())
				.unwrap_or_default();

			let Requires:Vec<&str> = Payload
				.map(|Each| Each.Requires.iter().map(String::as_str).collect())
				.unwrap_or_default();

			let Provides:Vec<&str> = Payload
				.map(|Each| Each.Provides.iter().map(String::as_str).collect())
				.unwrap_or_default();

			Out.push(Export::New(
				&format!("{}/{}", Each.Owner, Operation),

				&Each.Owner,

				&Each.Dialect.Name,

				Operation,

				"Composite/Dialect",

				&Each.Dialect.Version,

				&Inputs,

				&Outputs,

				&Requires,

				&Provides,

				&Each.Source,
			));
		}
	}

	Out.sort_by(|Left, Right| Left.ID.cmp(&Right.ID));

	let mut Seen:BBTreeSet<String> = BBTreeSet::new();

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

use Composite::Vocabulary::Export::Export::Struct as Export;

use crate::Declare::Contract::Declaration::Struct as Declaration;
