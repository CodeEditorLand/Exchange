//! # CLI::Run::Current: the current directory
//!
//! ## Contract
//!
//! - `Fn() -> Result<PathBuf>`: the current directory, refused when
//!   unavailable.
//!
//! ## Limits
//!
//! - Reads the process current directory only.

/// The current directory, refused when unavailable.
pub(super) fn Fn() -> Result<PathBuf> {

	std::env::current_dir().map_err(|Error| anyhow!("{Error}"))
}

use std::path::PathBuf;

use anyhow::{Result, anyhow};
