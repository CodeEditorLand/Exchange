//! # LibraryExchange::Catalog::Model::Custom_Row: one custom dialect summary
//!
//! ## Contract
//!
//! - `ModelCustom_Row`: one custom dialect summary.
//!
//! ## Limits
//!
//! - A data shape only; `Catalog::Fn` fills it.

/// Body of one custom dialect summary Container row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModelCustom_Row {
	/// Owning Element name.
	pub Owner: String,

	/// The declared dialect.
	pub Dialect: String,

	/// The declared dialect version.
	pub Version: String,

	/// Declaration site relative to the Land root.
	pub Source: String,

	/// Operations the dialect declares, in declaration order.
	pub Operations: Vec<String>,

	/// One projected payload row per operation.
	pub Exports: Vec<Payload>,
}

// Kind subject for one custom dialect summary row.
Carrier::Define_Container_Kind!(
	CustomRowKind,
	"ExchangeCustomRow",
	ModelCustom_Row,
	Columns =
		["Owner", "Dialect", "Version", "Source", "Operations", "Exports"]
);

/// Canonical Container row for one custom dialect summary.
pub type CustomRow = Carrier::ContainerSchema::Container<CustomRowKind>;

use crate::Declare::Contract::Payload::PayloadRow as Payload;
