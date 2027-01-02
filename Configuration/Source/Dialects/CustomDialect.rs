//! # LibraryExchange::Dialects::CustomDialect: one custom dialect declaration
//!
//! ## Contract
//!
//! - `DialectsCustomDialect`: one custom dialect declaration with its owning
//!   Element and source path (`Owner`, `Dialect`, `Payloads`, `Source`).
//!
//! ## Limits
//!
//! - A data shape only; `Custom::Fn` fills it.

/// Body of one custom dialect declaration Container row with its owning Element
/// and source path.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DialectsCustomDialect {
	/// Owning Element name, e.g. `Rest`.
	pub Owner: String,

	/// The declared dialect.
	pub Dialect: Dialect,

	/// Payload contracts declared by the optional `EXPORTS` constant.
	pub Payloads: Vec<crate::Declare::Contract::Payload::PayloadRow>,

	/// The declaration site (`Export.rs` or `Export.ts`).
	pub Source: String,
}

// Kind subject for one custom dialect declaration.
Carrier::Define_Container_Kind!(
	CustomDialectKind,
	"ExchangeCustomDialect",
	DialectsCustomDialect,
	Columns = ["Owner", "Dialect", "Payloads", "Source"]
);

/// Canonical Container row for one custom dialect declaration.
pub type CustomDialectRow = Carrier::ContainerSchema::Container<CustomDialectKind>;

use Composite::Vocabulary::Dialect::Dialect::DialectDialect as Dialect;
