//! # Exchange::Test::Recurse::StoreFamilyNodeIsReusedAndClassified: Store family nodes are reused
//!
//! ## Contract
//!
//! - Reusing an existing Store family node MUST report `Reuse` and classify
//!   the placement as `store-family`.
//!
//! ## Limits
//!
//! - Reads the Store family semantic nodes; no file scan.

/// An existing Store family node is reused and classified as a store family.
#[test]
fn Fn() {
	let Nodes = Exchange::Atlas::Store_Family_Nodes::Fn();

	let Export_Family = Nodes
		.iter()
		.find(|Each| Each.ID == "Land/Substrate/Store/Catalog/Family/Export")
		.expect("Store Export family")
		.clone();

	let Proposal = Proposal::New(
		"proposal.family",
		"Reuse Store Export family",
		"Reuse an existing Store family node",
		"Store",
		vec![],
		vec![],
		vec![Export_Family],
		vec![],
	)
	.expect("proposal");

	let Reading = Recurse::Fn(&Proposal, &crate::Support::Root::Fn())
		.expect("recurse");

	assert!(
		Reading.Reuse.iter().any(|Each| {
			Each == "node:Land/Substrate/Store/Catalog/Family/Export"
		}),
		"family node is reused: {:?}",
		Reading.Reuse
	);

	assert_eq!(Reading.Placement, "store-family");
}

use Composite::Structure::Proposal::Proposal::Struct as Proposal;
use Exchange::Recurse;
