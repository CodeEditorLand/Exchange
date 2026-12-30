//! # CLI::Run::Inspect::Dialects: print every Element dialect
//!
//! ## Contract
//!
//! - `Fn(<Root>) -> Result<()>`: scan and print every Element dialect.
//!
//! ## Limits
//!
//! - Prints human-readable lines only.

/// Scan and print every Element dialect.
pub(in crate::CLI::Run) fn Fn(Root:&Path) -> Result<()> {

	let Declarations = crate::Scan::Fn(Root).map_err(anyhow::Error::msg)?;

	let Dialects = crate::Dialects::All::Fn(&Declarations, Root)
		.map_err(anyhow::Error::msg)?;

	for Each in &Dialects {
		println!(
			"{}@{}: {}",

			Each.Name,

			Each.Version,

			Each.Operations.join(", ")
		);
	}

	println!("{} dialects", Dialects.len());

	Ok(())
}

use std::path::Path;

use anyhow::Result;
