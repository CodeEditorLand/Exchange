//! # CLI::Run::Artifact::Catalog: print the catalog summary
//!
//! ## Contract
//!
//! - `Fn(<Root>) -> Result<()>`: scan, project, resolve and print the typed
//!   catalog summary.
//!
//! ## Limits
//!
//! - Prints human-readable lines only.

/// Scan, project, resolve and print the typed catalog summary.
pub(in crate::CLI::Run) fn Fn(Root:&Path) -> Result<()> {

	let Summary = crate::Catalog::Fn(Root).map_err(anyhow::Error::msg)?;

	let Counts = &Summary.Body.Counts;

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

	Ok(())
}

use std::path::Path;

use anyhow::Result;
