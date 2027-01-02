//! # LibraryExchange::Catalog::Model::Summary: the whole catalog summary
//!
//! ## Contract
//!
//! - `ModelSummaryRowType`: the whole Exchange catalog summary.
//!
//! ## Limits
//!
//! - A data shape only; `Catalog::Fn` fills it.

/// Body of the whole Exchange catalog summary Container row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModelSummaryRowType {
	/// The counts derived from the rows.
	pub Counts: Counts,

	/// Distinct unresolved requirement keys, sorted.
	pub Unresolved_Keys: Vec<String>,

	/// One row per Element assembly, sorted by Element.
	pub Elements: Vec<ElementRow>,

	/// One row per custom dialect, sorted by dialect name.
	pub Custom: Vec<CustomRow>,
}

// Kind subject for the whole Exchange catalog summary.
Carrier::Define_Container_Kind!(
	CatalogSummaryKind,
	"ExchangeCatalogSummary",
	ModelSummaryRowType,
	Columns = ["Counts", "Unresolved_Keys", "Elements", "Custom"]
);

/// Canonical Container row for the whole Exchange catalog summary.
pub type CatalogSummary = Carrier::ContainerSchema::Container<CatalogSummaryKind>;

use super::{
	Counts::ModelCountsRowType as Counts,
	Custom_Row::CustomRow,
	Element_Row::ElementRow,
};
