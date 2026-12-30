//! # LibraryExchange::Checks::Atlas::Atlas_Check: one node check
//!
//! ## Contract
//!
//! - `Struct`: one generated atlas-node check (`ID`, `Parent`, `Depth`).
//!
//! ## Limits
//!
//! - A data shape only.

/// One generated atlas-node check.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Struct {

	/// The node id.
	pub ID:String,

	/// The node's parent, when any.
	pub Parent:Option<String>,

	/// The node's depth from a root.
	pub Depth:usize,
}
