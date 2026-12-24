//! # CLI::Run::Artifact::Catalog: write the catalog summary
//!
//! ## Contract
//!
//! - `Fn(<Root>) -> Result<()>`: scan, project, resolve and write the generated
//!   catalog summary.
//!
//! ## Limits
//!
//! - Prints human-readable lines only.

use std::path::Path;

use anyhow::Result;

/// Scan, project, resolve and write the generated catalog summary.
pub(in crate::CLI::Run) fn Fn(Root:&Path) -> Result<()> {
	let Summary = crate::Catalog::Fn(Root).map_err(anyhow::Error::msg)?;

	let At =
		crate::Catalog::Write::Fn(Root, &Summary).map_err(anyhow::Error::msg)?;

	let Counts = &Summary.Counts;

	println!(
		"{} assemblies, {} capabilities, {} materials, {} assembly exports, {} dialect operations, {} exports, {} unresolved ({} assembly + {} custom)",
		Counts.Assemblies,
		Counts.Capabilities,
		Counts.Materials,
		Counts.Assembly_Exports,
		Counts.Custom_Operations,
		Counts.Exports,
		Counts.Unresolved,
		Counts.Unresolved_Assembly,
		Counts.Unresolved_Custom
	);

	println!("wrote {}", At.display());

	Ok(())
}
