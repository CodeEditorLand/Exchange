//! # Exchange::Test::Recurse::ExistingAtlasNodeIsReusedAndClassified: existing Atlas nodes are reused
//!
//! ## Contract
//!
//! - Reusing an existing Atlas node MUST report `Reuse` and classify the
//!   placement from the node kinds.
//!
//! ## Limits
//!
//! - Reads the Element Atlas node files; no full file Atlas scan.

/// An existing Atlas node is reused and classified as a state machine.
#[test]
fn Fn() {
	let Atlas_Nodes = Exchange::Atlas::Atlas_Nodes::Fn(&crate::Support::Root::Fn())
		.expect("atlas nodes");

	let Watch = Atlas_Nodes
		.iter()
		.find(|Each| Each.ID == "Rest.Watch")
		.expect("Rest.Watch Atlas node")
		.clone();

	let Proposal = Proposal::New(
		"proposal.watch",
		"Reuse Watch machine",
		"Reuse the existing Watch state machine node",
		"Rest",
		vec![],
		vec![],
		vec![Watch],
		vec![],
	)
	.expect("proposal");

	let Reading = Recurse::Fn(&Proposal, &crate::Support::Root::Fn())
		.expect("recurse");

	assert!(
		Reading.Reuse.iter().any(|Each| Each == "node:Rest.Watch"),
		"Atlas node is reused: {:?}",
		Reading.Reuse
	);

	assert_eq!(Reading.Placement, "state-machine");
}

use Composite::Structure::Proposal::Proposal::Struct as Proposal;
use Exchange::Recurse;
