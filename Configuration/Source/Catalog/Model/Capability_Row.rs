//! # LibraryExchange::Catalog::Model::Capability_Row: one capability row
//!
//! ## Contract
//!
//! - `ModelCapability_Row`: one capability row of an Element assembly (`Key`,
//!   `Requires`).
//!
//! ## Limits
//!
//! - A data shape only; `Catalog::Fn` fills it.

/// Body of one capability row of an Element assembly Container row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModelCapability_Row {
	/// Provided capability key.
	pub Key: String,

	/// Requirement keys the capability export carries.
	pub Requires: Vec<String>,
}

// Kind subject for one capability row of an Element assembly.
Carrier::Define_Container_Kind!(
	CapabilityRowKind,
	"ExchangeCapabilityRow",
	ModelCapability_Row,
	Columns = ["Key", "Requires"]
);

/// Canonical Container row for one capability row of an Element assembly.
pub type CapabilityRow = Carrier::ContainerSchema::Container<CapabilityRowKind>;
