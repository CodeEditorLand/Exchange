//! # Exchange::Test::GeneratedChecks::Support::Root: the Land workspace root
//!
//! ## Contract
//!
//! - `Fn() -> PathBuf`: the Land workspace root from the Element's manifest
//!   directory.
//!
//! ## Limits
//!
//! - Reads `CARGO_MANIFEST_DIR` only.

/// The Land workspace root from the Element's manifest directory.
pub(crate) fn Fn() -> PathBuf {

	Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

use std::path::{Path, PathBuf};
