//! # LibraryExchange::Project: project Element assemblies into export records
//!
//! ## Contract
//!
//! - `Fn(<Declarations>) -> Vec<Export>`: each `Provides` key becomes one
//!   `Capability` export carrying the Element's `Requires`, and each material
//!   becomes one `Material` export carrying its Division/Operation and
//!   input/output pair; the result is sorted by `ID`.
//! - `MUST` key every record `Element/Name` so materials with the same name in
//!   different Elements stay distinct.
//! - `MUST` return records that pass `Composite::Export::Check`.
//!
//! ## Limits
//!
//! - Projects the declaration layer only; resolution and persistence belong to
//!   `Resolve` and `Publish`.

use Composite::Export::Export;

use crate::Declare::Declaration;

/// The version the first projection stamps on every record.
pub const Version:&str = "0.0.1";

/// Project declarations into export records.
pub fn Fn(Declarations:&[Declaration]) -> Vec<Export> {
	let mut Out:Vec<Export> = Vec::new();

	for Each in Declarations {
		let Requires:Vec<&str> =
			Each.Requires.iter().map(String::as_str).collect();

		for Key in &Each.Provides {
			Out.push(Export::New(
				&format!("{}/{}", Each.Element, Key),
				&Each.Element,
				"Capability",
				"Composite/Assembly",
				Version,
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
				"Material",
				&format!("{}/{}", Material.Division, Material.Operation),
				Version,
				&[Material.Input.as_str()],
				&[Material.Output.as_str()],
				&[],
				&[],
				&Each.Source,
			));
		}
	}

	Out.sort_by(|Left, Right| Left.ID.cmp(&Right.ID));

	Out
}
