//! # LibraryExchange::Generation::Artifact::Generated: the generation path
//!
//! ## Contract
//!
//! - `Fn(<Root>) -> PathBuf`: the derived generation catalog path under a Land
//!   root, `Element/Exchange/Configuration/Generated/Generation.json`.
//!
//! ## Limits
//!
//! - Joins path segments only; it does not check that the file exists.

/// The derived generation catalog path under a Land root.
pub fn Fn(Root:&Path) -> PathBuf {

	Root.join("Element")
		.join("Exchange")
		.join("Configuration")
		.join("Generated")
		.join("Generation.json")
}

use std::path::{Path, PathBuf};
