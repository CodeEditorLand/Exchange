//! # LibraryExchange::Checks::Atlas::Atlas_Check: one node check
//!
//! ## Contract
//!
//! - `AtlasAtlas_Check`: one generated atlas-node check (`ID`, `Parent`,
//!   `Depth`).
//!
//! ## Limits
//!
//! - A data shape only.

/// Body of one generated atlas-node check Container row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AtlasAtlas_Check {
	/// The node id.
	pub ID: String,

	/// The node's parent, when any.
	pub Parent: Option<String>,

	/// The node's depth from a root.
	pub Depth: usize,
}

// Kind subject for one generated atlas-node check.
Carrier::Define_Container_Kind!(
	AtlasCheckKind,
	"ExchangeAtlasCheck",
	AtlasAtlas_Check,
	Columns = ["ID", "Parent", "Depth"]
);

/// Canonical Container row for one generated atlas-node check.
pub type AtlasCheckRow = Carrier::ContainerSchema::Container<AtlasCheckKind>;
