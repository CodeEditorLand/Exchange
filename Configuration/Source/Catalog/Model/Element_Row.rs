//! # LibraryExchange::Catalog::Model::Element_Row: one Element summary
//!
//! ## Contract
//!
//! - `ModelElement_Row`: one Element's assembly summary.
//!
//! ## Limits
//!
//! - A data shape only; `Catalog::Fn` fills it.

/// Body of one Element's assembly summary Container row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModelElement_Row {
	/// Element name.
	pub Element: String,

	/// The Element's assembly dialect.
	pub Dialect: String,

	/// Declaration site relative to the Land root.
	pub Source: String,

	/// Requirement keys the assembly declares.
	pub Requires: Vec<String>,

	/// One row per `Provides` key.
	pub Capabilities: Vec<CapabilityRow>,

	/// One row per material.
	pub Materials: Vec<crate::Declare::Contract::Material::MaterialRow>,
}

// Kind subject for one Element assembly summary row.
Carrier::Define_Container_Kind!(
	ElementRowKind,
	"ExchangeElementRow",
	ModelElement_Row,
	Columns = [
		"Element",
		"Dialect",
		"Source",
		"Requires",
		"Capabilities",
		"Materials"
	]
);

/// Canonical Container row for one Element assembly summary.
pub type ElementRow = Carrier::ContainerSchema::Container<ElementRowKind>;

use super::Capability_Row::CapabilityRow;
