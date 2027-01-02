//! # LibraryExchange::Catalog::Relative: relative declaration paths
//!
//! ## Contract
//!
//! - `Fn(<Source>, <Root>) -> String`: turns an absolute declaration path into
//!   a forward-slash relative path.
//!
//! ## Limits
//!
//! - A path with no `<Root>` prefix is returned unchanged apart from its
//!   separators.

/// Turn an absolute declaration path into a forward-slash relative path.
pub(super) fn Fn(Source: &str, Root: &Path) -> String {
	let Path = Path::new(Source);

	let Relative = Path.strip_prefix(Root).unwrap_or(Path);

	Spatial::Path::Slash::Fn(&Relative.to_string_lossy())
}

use std::path::Path;
