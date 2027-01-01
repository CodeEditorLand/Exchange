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

	for Link in &Resolution.Body.Resolved {
		println!(
			"resolved: {} requires {} via {}",

			Link.Body.Requirer,

			Link.Body.Key,

			Link.Body.Providers.join(", ")
		);
	}

	for (Requirer, Key) in &Resolution.Body.Unresolved {
		println!("unresolved: {Requirer} requires {Key}");
	}

	println!(
		"{} resolved, {} unresolved, keys=[{}]",

		Resolution.Body.Resolved.len(),

		Resolution.Body.Unresolved.len(),

		crate::Resolve::Resolution::Unresolved_Keys::Fn(&Resolution).join(", ")
	);

	Ok(())
}

use std::path::Path;

use anyhow::Result;
