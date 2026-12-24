//! # LibraryExchange::Atlas::Node_ID: source path to file-node id
//!
//! ## Contract
//!
//! - `Fn(Source, Root) -> String`: turn a declaration source path into a
//!   file-node id under `Land`.
//!
//! ## Limits
//!
//! - Normalises separators to `/` and strips a leading `./`.

use std::path::Path;

/// Turn a declaration source path into a file-node id under `Land`.
pub(super) fn Fn(Source:&str, Root:&Path) -> String {
	let Path = Path::new(Source);

	let Relative = Path.strip_prefix(Root).unwrap_or(Path);

	let Text = Relative.to_string_lossy().replace('\\', "/");

	format!("Land/{}", Text.trim_start_matches("./"))
}
