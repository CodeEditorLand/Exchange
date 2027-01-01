//! # LibraryExchange::Generation::Artifact::Store: the generation-registry rows store path
//!
//! ## Contract
//!
//! - `Fn(<Root>) -> PathBuf`: the derived-knowledge store path under a Land
//!   root, `Target/Knowledge.redb`, whose `DerivedGenerationRegistry` rows are
//!   published by Maintain.
//!
//! ## Limits
//!
//! - Joins path segments only; it does not check that the store exists.

/// The derived-knowledge store path under a Land root.
pub fn Fn(Root: &Path) -> PathBuf { Root.join("Target").join("Knowledge.redb") }

use std::path::{Path, PathBuf};
