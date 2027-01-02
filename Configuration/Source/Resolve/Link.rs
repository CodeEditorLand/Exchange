//! # LibraryExchange::Resolve::Link: one resolved requirement edge
//!
//! ## Contract
//!
//! - `ResolveLinkRow`: one resolved requirement edge (`Requirer`, `Key`,
//!   `Providers`).
//!
//! ## Limits
//!
//! - A data shape only; `Fn` fills it.

/// Body of one resolved requirement edge Container row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolveLinkRow {
	/// The export that requires the key.
	pub Requirer: String,

	/// The required key.
	pub Key: String,

	/// The exports that provide the key.
	pub Providers: Vec<String>,
}

// Kind subject for one resolved requirement edge.
Carrier::Define_Container_Kind!(
	LinkKind,
	"ExchangeResolveLink",
	ResolveLinkRow,
	Columns = ["Requirer", "Key", "Providers"]
);

/// Canonical Container row for one resolved requirement edge.
pub type LinkRow = Carrier::ContainerSchema::Container<LinkKind>;
