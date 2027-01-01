//! # CLI::Run::Artifact::Generation: print the generation catalog
//!
//! ## Contract
//!
//! - `Fn(<Root>) -> Result<()>`: read the generation registry, validate it
//!   against the scan and print the typed derived generation catalog.
//!
//! ## Limits
//!
//! - Prints human-readable lines only.

/// Read the generation registry, validate it against the scan and print the
/// typed derived generation catalog.
pub(in crate::CLI::Run) fn Fn(Root:&Path) -> Result<()> {

	let Summary = crate::Generation::Fn(Root).map_err(anyhow::Error::msg)?;

	let Counts = &Summary.Body.Counts;

	println!(
		"{} owners, {} generators, {} outputs ({} registered, {} migrated, {} legacy, {} retired), {} dialects",

		Counts.Owners,

		Counts.Generators,

		Counts.Outputs,

		Counts.Registered,

		Counts.Migrated,

		Counts.Legacy,

		Counts.Retired,

		Counts.Dialects
	);

	Ok(())
}

use std::path::Path;

use anyhow::Result;
