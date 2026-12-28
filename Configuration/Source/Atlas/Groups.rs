//! # LibraryExchange::Atlas::Groups: source groups walked from the root
//!
//! ## Contract
//!
//! - `Const: &[&str]`: the source groups walked from the Land root (`Element`,
//!   `Substrate`, `Container`, `Documentation`, `Model`, `Require`, `Script`,
//!   `Generated`).
//!
//! ## Limits
//!
//! - A constant list only.

/// Source groups walked from the Land root.
pub(super) const Const:&[&str] = &[
	"Element",

	"Substrate",

	"Container",

	"Documentation",

	"Model",

	"Require",

	"Script",

	"Generated",
];
