//! # LibraryExchange::Catalog::Write: write the catalog summary JSON
//!
//! ## Contract
//!
//! - `Fn(<Root>, <Summary>) -> Result<PathBuf, String>`: writes the rendered
//!   JSON through `Hosted::File::Write::Fn` and returns the path.
//!
//! ## Limits
//!
//! - Refreshes the checked-in file when it differs; no other persistence.

/// Write the catalog summary JSON under the Land root.
pub fn Fn(Root:&Path, Summary:&Summary) -> Result<PathBuf, String> {

	let At = super::Generated::Fn(Root);

	Hosted::File::Write::Fn(&At, &JSON::Fn(Summary))?;

	Ok(At)
}

use std::path::{Path, PathBuf};

use crate::Catalog::{JSON, Model::Summary::Struct as Summary};
