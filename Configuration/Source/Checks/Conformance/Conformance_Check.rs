//! # LibraryExchange::Checks::Conformance::Conformance_Check: one check
//!
//! ## Contract
//!
//! - `ConformanceConformance_Check`: one generated export-conformance check
//!   (`ID`, `Dialect`, `Operation`).
//!
//! ## Limits
//!
//! - A data shape only.

/// Body of one generated export-conformance check Container row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConformanceConformance_Check {
	/// The export id.
	pub ID: String,

	/// The export dialect.
	pub Dialect: String,

	/// The export operation.
	pub Operation: String,
}

// Kind subject for one generated export-conformance check.
Carrier::Define_Container_Kind!(
	ConformanceCheckKind,
	"ExchangeConformanceCheck",
	ConformanceConformance_Check,
	Columns = ["ID", "Dialect", "Operation"]
);

/// Canonical Container row for one generated export-conformance check.
pub type ConformanceCheckRow = Carrier::ContainerSchema::Container<ConformanceCheckKind>;
