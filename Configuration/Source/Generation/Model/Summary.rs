//! # LibraryExchange::Generation::Model::Summary: the generation summary
//!
//! ## Contract
//!
//! - `Struct`: the derived generation catalog summary.
//!
//! ## Limits
//!
//! - A data shape only; `Generation::Fn` fills it.

/// Body of the derived generation catalog summary Container row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModelSummaryRowType {
	/// The derived counts.
	pub Counts:Counts,

	/// One row per registry owner, sorted by owner name.
	pub Owners:Vec<Owner_Row>,

	/// One row per registry generator, sorted by generator id.
	pub Generators:Vec<Generator_Row>,

	/// Output paths whose duplicate producer the registry `Overlaps` rows
	/// allowlist, sorted.
	pub Overlaps:Vec<String>,
}

/// Kind subject for the derived generation catalog summary.
Carrier::Define_Container_Kind!(GenerationSummaryKind, "ExchangeGenerationSummary", ModelSummaryRowType, Columns = ["Counts", "Owners", "Generators", "Overlaps"]);

/// Canonical Container row for the derived generation catalog summary.
pub type GenerationSummary = Carrier::Container<GenerationSummaryKind>;

use super::{
	Counts::ModelCountsRowType as Counts,
	Generator_Row::GeneratorRow,
	Owner_Row::OwnerRow,
};
