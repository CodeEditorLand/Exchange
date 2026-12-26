//! # CLI::Run::Inspect::Resolve: print every link and miss
//!
//! ## Contract
//!
//! - `Fn(<Root>) -> Result<()>`: scan, project, resolve and print every link
//!   and miss.
//!
//! ## Limits
//!
//! - Prints human-readable lines only.

/// Scan, project, resolve and print every link and miss.
pub(in crate::CLI::Run) fn Fn(Root:&Path) -> Result<()> {

	let Declarations = crate::Scan::Fn(Root).map_err(anyhow::Error::msg)?;

	let Exports =
		crate::Project::Fn(&Declarations, Root).map_err(anyhow::Error::msg)?;

	let Resolution = crate::Resolve::Fn(&Exports);

	for Link in &Resolution.Resolved {
		println!(
			"resolved: {} requires {} via {}",

			Link.Requirer,

			Link.Key,

			Link.Providers.join(", ")
		);
	}

	for (Requirer, Key) in &Resolution.Unresolved {
		println!("unresolved: {Requirer} requires {Key}");
	}

	println!(
		"{} resolved, {} unresolved, keys=[{}]",

		Resolution.Resolved.len(),

		Resolution.Unresolved.len(),

		Resolution.Unresolved_Keys().join(", ")
	);

	Ok(())
}

use std::path::Path;

use anyhow::Result;
