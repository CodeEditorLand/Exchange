//! # Exchange::Test::Recurse::NewNodeWithMissingParentIsReported: invalid proposed parents are unresolved
//!
//! ## Contract
//!
//! - A new proposal node whose parent is not an existing semantic node, a
//!   catalog id, another proposed node or a real path under the root MUST be
//!   reported as `parent:<node-id>:<parent-id>` in `Unresolved`.
//! - A proposed node under a real directory path or under another proposed node
//!   MUST NOT be reported as an unresolved parent.
//!
//! ## Limits
//!
//! - Reads the real tree's catalog, exports, Store families and Element Atlas
//!   nodes; the full file Atlas is not scanned.

/// Missing proposed parents are unresolved; real or proposed parents are not.
#[test]
fn Fn() {
	let Proposal = Proposal::New(
		"proposal.parent",
		"Parent validation",
		"Check proposed node parents against known and real nodes",
		"Demo",
		vec![],
		vec![],
		vec![
			Node::New(
				"Proposal.Orphan",
				"State",
				Some(
					"Land/Element/Rest/Configuration/Source/CLI/Run/Watch/\
					 DoesNotExist.rs",
				),
				&[],
			),
			Node::New(
				"Proposal.Group",
				"Element",
				Some("Land/Element/Mountain"),
				&[],
			),
			Node::New(
				"Proposal.Group.Child",
				"State",
				Some("Proposal.Group"),
				&[],
			),
		],
		vec![],
	)
	.expect("proposal");

	let Reading =
		Recurse::Fn(&Proposal, &crate::Support::Root::Fn()).expect("recurse");

	assert!(
		Reading.Body.Unresolved.iter().any(|Each| Each
			== "parent:Proposal.Orphan:Land/Element/Rest/Configuration/Source/CLI/Run/Watch/DoesNotExist.rs"),

		"missing parent must be reported: {:?}",

		Reading.Body.Unresolved
	);

	assert!(
		!Reading
			.Body
			.Unresolved
			.iter()
			.any(|Each| Each.starts_with("parent:Proposal.Group:")),
		"a real directory is a known parent: {:?}",
		Reading.Body.Unresolved
	);

	assert!(
		!Reading
			.Body
			.Unresolved
			.iter()
			.any(|Each| Each.starts_with("parent:Proposal.Group.Child:")),
		"another proposed node is a known parent: {:?}",
		Reading.Body.Unresolved
	);

	assert!(
		Reading
			.Body
			.Additions
			.iter()
			.any(|Each| Each == "node:Proposal.Orphan"),
		"the orphan node is still an addition: {:?}",
		Reading.Body.Additions
	);

	assert_eq!(Reading.Body.Placement, "state-machine");
}

use Composite::Structure::{
	Atlas::Node::AtlasNode as Node,
	Proposal::Proposal::ProposalProposal as Proposal,
};
use Exchange::Recurse;
