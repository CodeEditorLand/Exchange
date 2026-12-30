//! # LibraryExchange::Checks::Compatibility::Compatibility_Check: one check
//!
//! ## Contract
//!
//! - `Struct`: one generated compatibility check (`Dialect`, `Consumer`,
//!   `Provider`, `Expected`).
//!
//! ## Limits
//!
//! - A data shape only.

/// One generated compatibility check.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Struct {

	/// The dialect the check came from.
	pub Dialect:String,

	/// The consumer's required version.
	pub Consumer:Version,

	/// The provider's offered version.
	pub Provider:Version,

	/// The independently computed expectation.
	pub Expected:bool,
}

use Composite::Vocabulary::Version::Version::Struct as Version;
