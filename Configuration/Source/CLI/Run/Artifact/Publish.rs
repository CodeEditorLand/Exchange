//! # CLI::Run::Artifact::Publish: publish into the store
//!
//! ## Contract
//!
//! - `Fn(<Root>, <Store>) -> Result<()>`: scan, project and publish into the
//!   store.
//!
//! ## Limits
//!
//! - Prints human-readable lines only.

/// Scan, project and publish into the store.
pub(in crate::CLI::Run) fn Fn(
	Root: &Path,

	Store: Option<PathBuf>,
) -> Result<()> {
	let Declarations = crate::Scan::Fn(Root).map_err(anyhow::Error::msg)?;

	let Exports =
		crate::Project::Fn(&Declarations, Root).map_err(anyhow::Error::msg)?;

	let Dialects = crate::Dialects::All::Fn(&Declarations, Root)
		.map_err(anyhow::Error::msg)?;

	crate::Dialects::Check::Fn(&Exports, &Dialects)
		.map_err(anyhow::Error::msg)?;

	let Store =
		Store.unwrap_or_else(|| Root.join("Target").join("Knowledge.redb"));

	let Dialect_Rows = crate::Publish::Dialects::Fn(&Store, &Dialects)
		.map_err(anyhow::Error::msg)?;

	let Written =
		crate::Publish::Fn(&Store, &Exports).map_err(anyhow::Error::msg)?;

	let Proposals =
		crate::Recurse::Proposals::Fn(Root).map_err(anyhow::Error::msg)?;

	let Readings =
		crate::Recurse::Read_All::Fn(Root).map_err(anyhow::Error::msg)?;

	let Proposal_Rows = crate::Publish::Proposals::Fn(&Store, &Proposals)
		.map_err(anyhow::Error::msg)?;

	let Reading_Rows = crate::Publish::Readings::Fn(&Store, &Readings)
		.map_err(anyhow::Error::msg)?;

	println!(
		"published {Dialect_Rows} dialects, {Written} exports, {Proposal_Rows} proposals and {Reading_Rows} readings to {}",
		Store.display()
	);

	Ok(())
}

use std::path::{Path, PathBuf};

use anyhow::Result;
