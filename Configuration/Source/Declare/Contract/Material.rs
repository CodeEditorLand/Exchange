//! # LibraryExchange::Declare::Contract::Material: one material tuple
//!
//! ## Contract
//!
//! - `ContractMaterial`: one material tuple of an Element assembly (`Name`,
//!   `Division`, `Operation`, `Input`, `Output`).
//!
//! ## Limits
//!
//! - A data shape only; `Declare::Fn` fills it.

/// Body of one material tuple Container row of an Element assembly.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ContractMaterial {
	/// Material name.
	pub Name: String,

	/// Composite Division name.
	pub Division: String,

	/// Composite Operation name.
	pub Operation: String,

	/// Accepted input kind.
	pub Input: String,

	/// Emitted output kind.
	pub Output: String,
}

// Kind subject for one material tuple of an Element assembly.
Carrier::Define_Container_Kind!(
	MaterialKind,
	"ExchangeMaterial",
	ContractMaterial,
	Columns = ["Name", "Division", "Operation", "Input", "Output"]
);

/// Canonical Container row for one material tuple of an Element assembly.
pub type MaterialRow = Carrier::ContainerSchema::Container<MaterialKind>;
