//! # LibraryExchange::Checks::Conformance::Conformance_Check: one check
//!
//! ## Contract
//!
//! - `Struct`: one generated export-conformance check (`ID`, `Dialect`,
//!   `Operation`).
//!
//! ## Limits
//!
//! - A data shape only.

/// One generated export-conformance check.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Struct {

	/// The export id.
	pub ID:String,

	/// The export dialect.
	pub Dialect:String,

	/// The export operation.
	pub Operation:String,
}
