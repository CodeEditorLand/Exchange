//! # Exchange::Test::Recurse::NewExportWithUnresolvedRequirementIsReported: unresolved requirements are reported
//!
//! ## Contract
//!
//! - A proposal export with an unresolved requirement MUST report it.
//!
//! ## Limits
//!
//! - Reads the real tree's catalog and projected exports; no persistence.

use Composite::{
	Structure::Proposal::Proposal::Struct as Proposal,
	Vocabulary::Dialect::Dialect::Struct as Dialect,
	Vocabulary::Export::Export::Struct as Export,
};
use Exchange::Recurse;

/// A new export with an unresolved requirement reports additions and the miss.
#[test]
fn Fn() {
	let Dialect = Dialect::New("demo.contract", "0.1", &["one"]);

	let Export = Export::New(
		"Demo/one",
		"Demo",
		"demo.contract",
		"one",
		"Composite/Dialect",
		"0.1",
		&[],
		&[],
		&["clock"],
		&[],
		"Element/Demo/Configuration/Source/Export.rs",
	);

	let Proposal = Proposal::New(
		"proposal.new",
		"New Demo contract",
		"Add a new dialect and export requiring clock",
		"Demo",
		vec![Dialect],
		vec![Export],
		vec![],
		vec![],
	)
	.expect("proposal");

	let Reading = Recurse::Fn(&Proposal, &crate::Support::Root::Fn())
		.expect("recurse");

	assert!(
		Reading.Additions.iter().any(|Each| Each == "dialect:demo.contract")
	);

	assert!(Reading.Additions.iter().any(|Each| Each == "export:Demo/one"));

	assert!(
		Reading.Unresolved.iter().any(|Each| Each == "requires:clock"),
		"unresolved requirement: {:?}",
		Reading.Unresolved
	);

	assert_eq!(Reading.Placement, "mlir-guard");
}
