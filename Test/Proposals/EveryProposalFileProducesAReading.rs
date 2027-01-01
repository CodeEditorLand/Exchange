//! # Exchange::Test::Proposals::EveryProposalFileProducesAReading: one reading per proposal file
//!
//! ## Contract
//!
//! - `Recurse::Proposals::Fn` MUST read every `Proposal/*.proposal` file in id
//!   order and refuse duplicate ids.
//! - `Recurse::Read_All::Fn` MUST return one `Reading` per proposal; every
//!   reading MUST have a placement, a non-empty check list and a digest, and
//!   MUST cover the proposal id.
//! - The checked-in examples MUST include the guard, state-machine,
//!   mlir-component and store-family placements.
//!
//! ## Limits
//!
//! - Reads the checked-in `Element/Exchange/Proposal` directory; no store or
//!   lifecycle is exercised.

/// Every checked-in proposal file produces one valid reading.
#[test]
fn Fn() {

	let Root = crate::Support::Root::Fn();

	let Proposals = Recurse::Proposals::Fn(&Root).expect("proposal directory");

	assert!(!Proposals.is_empty(), "checked-in proposals are discovered");

	let Readings = Recurse::Read_All::Fn(&Root).expect("read all proposals");

	assert_eq!(Readings.len(), Proposals.len());

	let mut Seen: BBTreeSet<String> = BBTreeSet::new();

	for Reading in &Readings {
		assert!(
			Seen.insert(Reading.Body.Proposal.clone()),

			"duplicate reading"
		);

		assert!(!Reading.Body.Placement.is_empty(), "placement is present");

		assert!(!Reading.Body.Checks.is_empty(), "checks are listed");

		assert_eq!(Reading.Body.Digest.len(), 64, "reading has a digest");
	}

	assert_eq!(Seen.len(), Proposals.len());

	let Placements: BBTreeSet<&str> =
		Readings.iter().map(|Each| Each.Body.Placement.as_str()).collect();

	for Expected in
		["mlir-guard", "state-machine", "mlir-component", "store-family"]
	{
		assert!(
			Placements.contains(Expected),

			"checked-in proposal covers `{Expected}`: {Placements:?}"
		);
	}
}

use Exchange::Recurse;

use bbtree::unsync::BBTreeSet;
