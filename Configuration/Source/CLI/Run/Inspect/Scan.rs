//! # CLI::Run::Inspect::Scan: print each Element assembly
//!
//! ## Contract
//!
//! - `Fn(<Root>) -> Result<()>`: scan and print each Element assembly.
//!
//! ## Limits
//!
//! - Prints human-readable lines only.

/// Scan and print each Element assembly.
pub(in crate::CLI::Run) fn Fn(Root:&Path) -> Result<()> {

	let Declarations = crate::Scan::Fn(Root).map_err(anyhow::Error::msg)?;

	for Each in &Declarations {
		println!(
			"{}: {} materials, requires=[{}], provides=[{}]",

			Each.Element,

			Each.Materials.len(),

			Each.Requires.join(", "),

			Each.Provides.join(", ")
		);
	}

	println!("{} declarations", Declarations.len());

	Ok(())
}

use std::path::Path;

use anyhow::Result;
