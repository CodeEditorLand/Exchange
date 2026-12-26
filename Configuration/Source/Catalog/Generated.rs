//! # LibraryExchange::Catalog::Generated: the catalog summary path
//!
//! ## Contract
//!
//! - `Fn(<Root>) -> PathBuf`: the catalog summary path under a Land root,
//!   `Element/Exchange/Configuration/Generated/Catalog.json`.
//!
//! ## Limits
//!
//! - Joins path segments only; it does not check that the file exists.

/// The catalog summary path under a Land root.
pub fn Fn(Root:&Path) -> PathBuf {

	Root.join("Element")
		.join("Exchange")
		.join("Configuration")
		.join("Generated")
		.join("Catalog.json")
}

use std::path::{Path, PathBuf};
