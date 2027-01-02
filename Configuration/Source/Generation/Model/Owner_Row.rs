//! # LibraryExchange::Generation::Model::Owner_Row: one generation owner row
//!
//! ## Contract
//!
//! - `ModelOwner_Row`: one generation owner row derived from the registry and
//!   the Exchange scan.
//!
//! ## Limits
//!
//! - A data shape only; `Generation::Fn` fills it.

/// Body of one generation owner row derived from the registry and the Exchange
/// scan.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModelOwner_Row {
	/// Owner name (`Maintain`, `Exchange`, `Common`).
	pub Name: String,

	/// Owner root relative to the Land root (`Element/<Name>`).
	pub Root: String,

	/// Capabilities the owner provides.
	pub Provides: Vec<String>,

	/// Dialects Exchange scans for this owner, sorted.
	pub Dialects: Vec<String>,

	/// Number of registry generator rows this owner declares.
	pub Generators: usize,
}

// Kind subject for one generation owner row.
Carrier::Define_Container_Kind!(
	OwnerRowKind,
	"ExchangeOwnerRow",
	ModelOwner_Row,
	Columns = ["Name", "Root", "Provides", "Dialects", "Generators"]
);

/// Canonical Container row for one generation owner row.
pub type OwnerRow = Carrier::ContainerSchema::Container<OwnerRowKind>;
