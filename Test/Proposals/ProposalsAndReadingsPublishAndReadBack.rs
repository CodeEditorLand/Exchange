//! # Exchange::Test::Proposals::ProposalsAndReadingsPublishAndReadBack: publish and read back
//!
//! ## Contract
//!
//! - `Publish::Proposals::Fn` writes proposals to `Store::Interface::Exchange::Proposal`
//!   and `Publish::Readings::Fn` writes readings to
//!   `Store::Interface::Exchange::Reading`; both read back with the same count.
//!
//! ## Limits
//!
//! - Uses a scratch store under the system temp directory.

/// Proposals and readings publish to the store and read back.
#[test]
fn Fn() {
	let Root = crate::Support::Root::Fn();

	let At = TestSupport::Scratch::File::Fn("land-proposals", "store", "redb");

	let Proposals = Recurse::Proposals::Fn(&Root).expect("proposals");

	let Readings = Recurse::Read_All::Fn(&Root).expect("readings");

	assert_eq!(
		Publish::Proposals::Fn(&At, &Proposals).expect("publish proposals"),
		Proposals.len()
	);

	assert_eq!(
		Publish::Readings::Fn(&At, &Readings).expect("publish readings"),
		Readings.len()
	);

	assert_eq!(
		Store::Interface::Exchange::Proposal::Read(&At).expect("read proposals").len(),
		Proposals.len()
	);

	assert_eq!(
		Store::Interface::Exchange::Reading::Read(&At).expect("read readings").len(),
		Readings.len()
	);

	TestSupport::Scratch::Clean::Fn(&At);
}

use Exchange::{Publish, Recurse};
