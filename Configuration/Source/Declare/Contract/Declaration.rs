//! # LibraryExchange::Declare::Contract::Declaration: one assembly declaration
//!
//! ## Contract
//!
//! - `ContractDeclaration`: one Element assembly declaration (`Element`,
//!   `Materials`, `Requires`, `Provides`, `Source`).
//!
//! ## Limits
//!
//! - A data shape only; `Declare::Fn` fills it.

/// Body of one Element assembly declaration Container row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ContractDeclaration {
	/// Element name.
	pub Element: String,

	/// Materials the Element implements.
	pub Materials: Vec<MaterialRow>,

	/// Provider keys the Element requires.
	pub Requires: Vec<String>,

	/// Provider keys the Element provides.
	pub Provides: Vec<String>,

	/// The declaration site.
	pub Source: String,
}

// Kind subject for one Element assembly declaration.
Carrier::Define_Container_Kind!(
	DeclarationKind,
	"ExchangeDeclaration",
	ContractDeclaration,
	Columns = ["Element", "Materials", "Requires", "Provides", "Source"]
);

/// Canonical Container row for one Element assembly declaration.
pub type DeclarationRow = Carrier::ContainerSchema::Container<DeclarationKind>;

use super::Material::MaterialRow;
