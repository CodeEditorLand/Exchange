//! # LibraryExchange::Scan: read every Element's Composite assembly
//!
//! ## Contract
//!
//! - `Fn(<Root>) -> Result<Vec<Declaration>, String>`: for each directory under
//!   `<Root>/Element` with `Configuration/Source/Assembly.rs` or
//!   `Configuration/Source/Runtime/Assembly.rs`, parse the `Element_Assembly!`
//!   declaration; return them sorted by Element.
//! - `MUST` skip an Element without an `Assembly.rs` rather than invent one.
//! - `MUST` refuse an unparsable declaration in any Element that has one.
//!
//! ## Limits
//!
//! - Reads source only; it does not compile or import any Element crate.
//! - Reads the standard `Configuration/Source/Assembly.rs` path or its
//!   `Runtime/Assembly.rs` category path only.
//! - Assembly existence is resolved through the canonical
//!   `Store::Derived::SourceInventory::File_Facts::File_Exists` path fact; the
//!   scan keeps no local `is_file` probe.

/// Scan one Element tree.
pub fn Fn(Root: &Path) -> Result<Vec<Declaration>, String> {
	let mut Out: Vec<Declaration> = Vec::new();

	for Entry in Hosted::Walk::Entries::Fn(&Root.join("Element")) {
		if !Entry.is_dir() {
			continue;
		}

		for Assembly in [
			Entry.join("Configuration").join("Source").join("Assembly.rs"),
			Entry
				.join("Configuration")
				.join("Source")
				.join("Runtime")
				.join("Assembly.rs"),
		] {
			let Relative = Spatial::Path::Relative_Or::Fn(Root, &Assembly);

			if !Store::Derived::SourceInventory::File_Facts::File_Exists(Root, &Relative)
			{
				continue;
			}

			Out.push(Declare::Fn(&Assembly)?);

			break;
		}
	}

	Out.sort_by(|Left, Right| Left.Body.Element.cmp(&Right.Body.Element));

	Ok(Out)
}

use std::path::Path;

use crate::Declare::{
	self,
	Contract::Declaration::DeclarationRow as Declaration,
};
