//! # LibraryExchange::Dialects: the Element dialect catalog
//!
//! ## Contract
//!
//! - `Name(<Element>) -> String`: `<element-lowercase>.assembly`, the dialect
//!   an Element's `Element_Assembly!` declaration owns.
//! - `Fn(<Declarations>) -> Vec<Dialect>`: one dialect per Element, version
//!   `0.1`, operations `capability` and `material`, sorted by name and unique.
//! - `Custom(<Root>) -> Result<Vec<Dialect>, String>`: one dialect per
//!   `Element/*/Configuration/Source/Export.rs` or `Element/*/Source/Export.ts`
//!   `DIALECT` constant, carrying the optional `EXPORTS` payloads whose
//!   operations belong to that dialect.
//! - `All(<Declarations>, <Root>) -> Result<Vec<Dialect>, String>`: the merged
//!   catalog; duplicate dialect names are refused.
//! - `Check(<Exports>, <Dialects>) -> Result<(), String>`: every export names a
//!   known dialect and an operation that dialect declares; every dialect
//!   descriptor passes `Composite::Dialect::Check`.
//!
//! ## Limits
//!
//! - Assembly dialects are derived; custom dialects are declared by a single
//!   `DIALECT` constant per `Export.rs`/`Export.ts` plus an optional `EXPORTS`
//!   payload constant.
//! - No persistence yet; the catalog is rebuilt from source on each scan.

use std::{collections::BTreeSet, path::Path};

use Composite::Dialect::Dialect;

use crate::Declare::Declaration;

/// One custom dialect declaration with its owning Element and source path.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Custom_Dialect {
	/// Owning Element name, e.g. `Rest`.
	pub Owner:String,

	/// The declared dialect.
	pub Dialect:Dialect,

	/// Payload contracts declared by the optional `EXPORTS` constant.
	pub Payloads:Vec<crate::Declare::Payload>,

	/// The declaration site (`Export.rs` or `Export.ts`).
	pub Source:String,
}

/// The version the first Element assemblies declare.
pub const Version:&str = "0.1";

/// The operations an assembly dialect declares.
pub const Operations:&[&str] = &["capability", "material"];

/// The dialect name for one Element's assembly.
pub fn Name(Element:&str) -> String {
	format!("{}.assembly", Element.to_lowercase())
}

/// Build one dialect per Element assembly.
pub fn Fn(Declarations:&[Declaration]) -> Vec<Dialect> {
	let mut Out:Vec<Dialect> = Declarations
		.iter()
		.map(|Each| Dialect::New(&Name(&Each.Element), Version, Operations))
		.collect();

	Out.sort_by(|Left, Right| Left.Name.cmp(&Right.Name));

	Out.dedup_by(|Left, Right| Left.Name == Right.Name);

	Out
}

/// Build the custom dialects declared by `Export.rs` or `Export.ts`.
pub fn Custom(Root:&Path) -> Result<Vec<Custom_Dialect>, String> {
	let mut Out:Vec<Custom_Dialect> = Vec::new();

	for Entry in Hosted::Walk::Entries::Fn(&Root.join("Element")) {
		if !Entry.is_dir() {
			continue;
		}

		let Owner = Entry
			.file_name()
			.map(|Each| Each.to_string_lossy().to_string())
			.unwrap_or_default();

		for Path in [
			Entry.join("Configuration").join("Source").join("Export.rs"),
			Entry.join("Source").join("Export.ts"),
		] {
			if !Path.is_file() {
				continue;
			}

			let Dialect = crate::Declare::Dialect(&Path)?;

			let Payloads = crate::Declare::Exports(&Path)?;

			for Payload in &Payloads {
				if !Dialect.Has(&Payload.Operation) {
					return Err(format!(
						"{}: EXPORTS operation `{}` is outside dialect `{}`",

						Path.display(),

						Payload.Operation,

						Dialect.Name
					));
				}
			}

			Out.push(Custom_Dialect {
				Owner:Owner.clone(),

				Dialect,

				Payloads,

				Source:Path.display().to_string(),
			});
		}
	}

	Out.sort_by(|Left, Right| Left.Dialect.Name.cmp(&Right.Dialect.Name));

	Ok(Out)
}

/// Build and check the full catalog: assembly dialects plus custom dialects.
pub fn All(
	Declarations:&[Declaration],

	Root:&Path,
) -> Result<Vec<Dialect>, String> {
	let mut Out:Vec<Dialect> = Fn(Declarations);

	Out.extend(Custom(Root)?.into_iter().map(|Each| Each.Dialect));

	Out.sort_by(|Left, Right| Left.Name.cmp(&Right.Name));

	let mut Seen:BTreeSet<String> = BTreeSet::new();

	for Each in &Out {
		Each.Check()?;

		if !Seen.insert(Each.Name.clone()) {
			return Err(format!("dialect `{}` is declared twice", Each.Name));
		}
	}

	Ok(Out)
}

/// Check every export against the dialect catalog.
pub fn Check(
	Exports:&[Composite::Export::Export],

	Dialects:&[Dialect],
) -> Result<(), String> {
	for Each in Dialects {
		Each.Check()?;
	}

	for Each in Exports {
		let Some(Found) = Dialects.iter().find(|One| One.Name == Each.Dialect)
		else {
			return Err(format!(
				"export `{}` names unknown dialect `{}`",
				Each.ID, Each.Dialect
			));
		};

		if !Found.Has(&Each.Operation) {
			return Err(format!(
				"export `{}` names operation `{}` outside dialect `{}`",
				Each.ID, Each.Operation, Each.Dialect
			));
		}
	}

	Ok(())
}
