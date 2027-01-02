//! # LibraryExchange::Checks::Compatibility::Compatibility_Check: one check
//!
//! ## Contract
//!
//! - `CompatibilityCompatibility_Check`: one generated compatibility check
//!   (`Dialect`, `Consumer`, `Provider`, `Expected`).
//!
//! ## Limits
//!
//! - A data shape only.

/// Body of one generated compatibility check Container row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompatibilityCompatibility_Check {
	/// The dialect the check came from.
	pub Dialect: String,

	/// The consumer's required version.
	pub Consumer: Version,

	/// The provider's offered version.
	pub Provider: Version,

	/// The independently computed expectation.
	pub Expected: bool,
}

// Kind subject for one generated compatibility check.
Carrier::Define_Container_Kind!(
	CompatibilityCheckKind,
	"ExchangeCompatibilityCheck",
	CompatibilityCompatibility_Check,
	Columns = ["Dialect", "Consumer", "Provider", "Expected"]
);

/// Canonical Container row for one generated compatibility check.
pub type CompatibilityCheckRow = Carrier::ContainerSchema::Container<CompatibilityCheckKind>;

use Composite::Vocabulary::Version::Version::VersionVersion as Version;
