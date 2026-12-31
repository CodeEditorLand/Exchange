//! # Exchange::Test::Recurse::ConflictingDialectIsReported: a conflicting dialect is reported
//!
//! ## Contract
//!
//! - A same-name dialect with a different definition MUST report `Conflict`.
//!
//! ## Limits
//!
//! - Reads the real tree's catalog; no persistence.

/// A same-name dialect with a different definition is reported as a conflict.
#[test]
fn Fn() {
	let Proposal = Proposal::New(
		"proposal.conflict",
		"Conflicting Rest schema",
		"Declare a different rest.schema definition",
		"Rest",
		vec![Dialect::New("rest.schema", "9.9", &["schema"])],
		vec![],
		vec![],
		vec![],
	)
	.expect("proposal");

	let Reading =
		Recurse::Fn(&Proposal, &crate::Support::Root::Fn()).expect("recurse");

	assert!(
		Reading.Body.Conflicts.iter().any(|Each| Each == "dialect:rest.schema"),
		"conflict is reported: {:?}",
		Reading.Body.Conflicts
	);
}

use Composite::{
	Structure::Proposal::Proposal::ProposalProposal as Proposal,
	Vocabulary::Dialect::Dialect::DialectDialect as Dialect,
};
use Exchange::Recurse;
