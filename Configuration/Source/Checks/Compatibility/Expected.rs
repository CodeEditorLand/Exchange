//! # LibraryExchange::Checks::Compatibility::Expected: the version rule
//!
//! ## Contract
//!
//! - `Fn(Consumer, Provider) -> bool`: the documented compatibility rule, used
//!   as the test oracle.
//!
//! ## Limits
//!
//! - Encodes the version policy; changing the policy requires updating this
//!   oracle.

/// The documented compatibility rule, used as the test oracle.
pub(super) fn Fn(Consumer: &Version, Provider: &Version) -> bool {
	if Consumer.Major != Provider.Major {
		return false;
	}

	if Consumer.Minor != Provider.Minor {
		return Consumer.Minor < Provider.Minor;
	}

	Consumer.Patch.unwrap_or(0) <= Provider.Patch.unwrap_or(0)
}

use Composite::Vocabulary::Version::Version::VersionVersion as Version;
