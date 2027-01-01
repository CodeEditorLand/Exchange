//! # CLI::Run::Inspect::Project: print the export counts
//!
//! ## Contract
//!
//! - `Fn(<Root>) -> Result<()>`: scan, project and print the export counts.
//!
//! ## Limits
//!
//! - Prints human-readable lines only.

/// Scan, project and print the export counts.
pub(in crate::CLI::Run) fn Fn(Root:&Path) -> Result<()> {

	let Declarations = crate::Scan::Fn(Root).map_err(anyhow::Error::msg)?;

	let Exports =
		crate::Project::Fn(&Declarations, Root).map_err(anyhow::Error::msg)?;

	let Capabilities =
		Exports
			.iter()
			.filter(|Each| {
				Each.Operation == Operation::Enum::Capability.As_Str()
			})
			.count();

	let Materials =
		Exports
			.iter()
			.filter(|Each| {
				Each.Operation == Operation::Enum::Material.As_Str()
			})
			.count();

	let Dialect_Operations =
		Exports.len().saturating_sub(Capabilities + Materials);

	println!(
		"{} exports ({} capabilities, {} materials, {} dialect operations)",

		Exports.len(),

		Capabilities,

		Materials,

		Dialect_Operations
	);

	Ok(())
}

use std::path::Path;

use anyhow::Result;

use Composite::Vocabulary::Dialect::Operation::DialectOperation as Operation;
