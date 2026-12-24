//! # Exchange::Test::Recurse::NewWiringNodeIsClassifiedAsComponent: a new wiring node is a component
//!
//! ## Contract
//!
//! - New wiring nodes MUST classify the placement as `mlir-component`.
//!
//! ## Limits
//!
//! - Reads the real tree's catalog and projected exports; no persistence.

/// A new wiring node is reported as an addition and classified as a component.
#[test]
fn Fn() {
	let Node = Composite::Structure::Atlas::Node::Struct::New(
		"Land/Element/Mountain/Wiring/NewTile",
		"Wiring",
		Some("Land/Element/Mountain"),
		&[("name", "NewTile")],
	);

	let Proposal = Proposal::New(
		"proposal.wiring",
		"New wiring tile",
		"Add a new wiring graph node",
		"Mountain",
		vec![],
		vec![],
		vec![Node],
		vec![],
	)
	.expect("proposal");

	let Reading = Recurse::Fn(&Proposal, &crate::Support::Root::Fn())
		.expect("recurse");

	assert!(
		Reading
			.Additions
			.iter()
			.any(|Each| Each == "node:Land/Element/Mountain/Wiring/NewTile")
	);

	assert_eq!(Reading.Placement, "mlir-component");
}

use Composite::Structure::Proposal::Proposal::Struct as Proposal;
use Exchange::Recurse;
