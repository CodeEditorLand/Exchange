//! # CLI::Run::Summary: print the combined counts and unresolved keys
//!
//! ## Contract
//!
//! - `Fn(<Root>) -> Result<()>`: print the combined counts and unresolved keys.
//!
//! ## Limits
//!
//! - Prints human-readable lines only.

/// Print the combined counts and unresolved keys.
pub(super) fn Fn(Root:&Path) -> Result<()> {

	let Summary = crate::Catalog::Fn(Root).map_err(anyhow::Error::msg)?;

	let Counts = &Summary.Body.Counts;

	println!("assemblies: {}", Counts.Assemblies);

	println!("dialects: {}", Counts.Dialects);

	println!("capabilities: {}", Counts.Capabilities);

	println!("materials: {}", Counts.Materials);

	println!("assembly exports: {}", Counts.Assembly_Exports);

	println!("custom dialect operations: {}", Counts.Custom_Operations);

	println!("exports: {}", Counts.Exports);

	println!(
		"unresolved: {} ({} assembly + {} custom) keys=[{}]",

		Counts.Unresolved,

		Counts.Unresolved_Assembly,

		Counts.Unresolved_Custom,

		Summary.Body.Unresolved_Keys.join(", ")
	);

	Ok(())
}

use std::path::Path;

use anyhow::Result;
