//! # Exchange::Test::Proposals::ProposalsAndReadingsPublishAndReadBack: publish and read back
//!
//! ## Contract
//!
//! - `Publish::Proposals::Fn` writes proposals to `Store::Interface::Proposal`
//!   and `Publish::Readings::Fn` writes readings to
//!   `Store::Interface::Reading`; both read back with the same count.
//!
//! ## Limits
//!
//! - Uses a scratch store under the system temp directory.

/// Proposals and readings publish to the store and read back.
#[test]
fn Fn() {
	let Root = crate::Support::Root::Fn();

	let At = std::env::temp_dir()
		.join(format!("land-proposals-{}.redb", std::process::id()));

	let _ = std::fs::remove_file(&At);

	let Proposals = Recurse::Proposals::Fn(&Root).expect("proposals");

	let Readings = Recurse::Read_All::Fn(&Root).expect("readings");

	let Proposal_Rows =
		Publish::Proposals::Fn(&At, &Proposals).expect("publish proposals");

	assert_eq!(Proposal_Rows, Proposals.len());

	let Reading_Rows =
		Publish::Readings::Fn(&At, &Readings).expect("publish readings");

	assert_eq!(Reading_Rows, Readings.len());

	assert_eq!(
		Store::Interface::Proposal::Read(&At).expect("read proposals").len(),
		Proposals.len()
	);

	assert_eq!(
		Store::Interface::Reading::Read(&At).expect("read readings").len(),
		Readings.len()
	);

	let _ = std::fs::remove_file(&At);
}

use Exchange::{Publish, Recurse};
