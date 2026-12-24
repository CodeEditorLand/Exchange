//! # LibraryExchange::Generation::Artifact::Write: write the generation JSON
//!
//! ## Contract
//!
//! - `Fn(<Root>, <Summary>) -> Result<PathBuf, String>`: writes the rendered
//!   JSON through `Hosted::File::Write::Fn` and returns the path.
//!
//! ## Limits
//!
//! - Refreshes the checked-in file when it differs; no other persistence.

use std::path::{Path, PathBuf};

use crate::Generation::Json;
use crate::Generation::Model::Summary::Struct as Summary;

/// Write the derived generation catalog JSON under the Land root.
pub fn Fn(Root:&Path, Summary:&Summary) -> Result<PathBuf, String> {
	let At = super::Generated::Fn(Root);

	Hosted::File::Write::Fn(&At, &Json::Fn(Summary))?;

	Ok(At)
}
