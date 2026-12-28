//! # Exchange::Test::Exchange::Support::GenerationScratch: a scratch generation tree
//!
//! ## Contract
//!
//! - `Fn(Tag, Registry) -> PathBuf`: writes a scratch tree with one Maintain
//!   assembly and one generation registry and returns its root.
//!
//! ## Limits
//!
//! - Writes under the system temp directory; the caller removes the tree.

/// Write a scratch tree with one Maintain assembly and one generation registry.
pub(crate) fn Fn(Tag:&str, Registry:&str) -> PathBuf {

	let Root = std::env::temp_dir()
		.join(format!("land-exchange-generation-{Tag}-{}", std::process::id()));

	let _ = std::fs::remove_dir_all(&Root);

	let Assembly = Root
		.join("Element")
		.join("Maintain")
		.join("Configuration")
		.join("Source")
		.join("Assembly.rs");

	std::fs::create_dir_all(Assembly.parent().expect("assembly parent"))
		.expect("create assembly scratch");

	std::fs::write(
		&Assembly,

		"Element_Assembly! { Name: \"Maintain\", Materials: [], Requires: [], Provides: [\"maintenance\"] }\n",
	)
	.expect("write assembly scratch");

	let Model = Root.join("Element").join("Maintain").join("Model");

	std::fs::create_dir_all(&Model).expect("create model scratch");

	std::fs::write(Model.join("Generation.json"), Registry)
		.expect("write registry scratch");

	Root
}

use std::path::PathBuf;
