//! # CLI::Run::Inspect::Atlas: print the atlas summary
//!
//! ## Contract
//!
//! - `Fn(<Root>) -> Result<()>`: ingest the tree and print the atlas summary.
//!
//! ## Limits
//!
//! - Prints human-readable lines only.

/// Ingest the tree and print the atlas summary.
pub(in crate::CLI::Run) fn Fn(Root:&Path) -> Result<()> {

	let Each = crate::Atlas::Fn(Root).map_err(anyhow::Error::msg)?;

	let Depth = Each
		.Nodes
		.iter()
		.filter_map(|Node| Each.Depth(&Node.Body.ID))
		.max()
		.unwrap_or(0);

	println!(
		"{} nodes, max depth {Depth}, digest {}",

		Each.Count(),

		Each.Digest
	);

	Ok(())
}

use std::path::Path;

use anyhow::Result;
