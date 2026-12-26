//! # LibraryExchange::Atlas::Skip: directories never walked
//!
//! ## Contract
//!
//! - `Const: &[&str]`: directories never walked (`Target`, `target`,
//!   `node_modules`, `Dependency`, `.git`, `.turbo`, `.cargo`, `dist`, `build`,
//!   `out`, `obj`, `vendor`).
//!
//! ## Limits
//!
//! - A constant list only.

/// Directories never walked.
pub(super) const Const:&[&str] = &[
	"Target",

	"target",

	"node_modules",

	"Dependency",

	".git",

	".turbo",

	".cargo",

	"dist",

	"build",

	"out",

	"obj",

	"vendor",
];
