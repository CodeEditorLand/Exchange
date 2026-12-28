//! # LibraryExchange::Generation::Artifact::Registry: the registry path
//!
//! ## Contract
//!
//! - `Fn(<Root>) -> PathBuf`: the Maintain generation registry path under a
//!   Land root, `Element/Maintain/Model/Generation.json`.
//!
//! ## Limits
//!
//! - Joins path segments only; it does not check that the file exists.

/// The Maintain generation registry path under a Land root.
pub fn Fn(Root:&Path) -> PathBuf {

	Root.join("Element").join("Maintain").join("Model").join("Generation.json")
}

use std::path::{Path, PathBuf};
