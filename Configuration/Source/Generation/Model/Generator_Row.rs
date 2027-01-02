//! # LibraryExchange::Generation::Model::Generator_Row: one generator row
//!
//! ## Contract
//!
//! - `ModelGenerator_Row`: one generator row projected from the Maintain
//!   generation registry (`ID`, `Owner`, `Producer`, `Source`, `Status`,
//!   `Outputs`).
//!
//! ## Limits
//!
//! - A data shape only; `Generation::Fn` fills it.

/// Body of one generator row projected from the Maintain generation registry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModelGenerator_Row {
	/// Stable generator id (`<Owner>.<Surface>.<Name>`).
	pub ID: String,

	/// Owning owner name.
	pub Owner: String,

	/// Provenance producer stamped on the generated output.
	pub Producer: String,

	/// Generator source relative to the Land root.
	pub Source: String,

	/// Migration status: `Registered`, `Migrated`, `Legacy` or `Retired`.
	pub Status: String,

	/// Generated outputs: a Land-root-relative path or a `path#Section` slice.
	pub Outputs: Vec<String>,
}

// Kind subject for one generation registry generator row.
Carrier::Define_Container_Kind!(
	GeneratorRowKind,
	"ExchangeGeneratorRow",
	ModelGenerator_Row,
	Columns = ["ID", "Owner", "Producer", "Source", "Status", "Outputs"]
);

/// Canonical Container row for one generation registry generator row.
pub type GeneratorRow = Carrier::ContainerSchema::Container<GeneratorRowKind>;
