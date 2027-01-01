//! # Exchange::Test::Recurse::NewExportWithUnresolvedRequirementIsReported: unresolved requirements are reported
//!
//! ## Contract
//!
//! - A proposal export with an unresolved requirement MUST report it.
//!
//! ## Limits
//!
//! - Reads the real tree's catalog and projected exports; no persistence.

/// A new export with an unresolved requirement reports additions and the miss.
#[test]
fn Fn() {

	let Proposal = Proposal::New::Fn(
		"proposal.new",

		"New Demo contract",

		"Add a new dialect and export requiring clock",

		"Demo",

		vec![Dialect::New("demo.contract", "0.1", &["one"])],

		vec![Export::New(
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
		)],

		vec![],

		vec![],
	)
	.expect("proposal");

	let Reading =
		Recurse::Fn(&Proposal, &crate::Support::Root::Fn()).expect("recurse");

	assert!(
		Reading
			.Body
			.Additions
			.iter()
			.any(|Each| Each == "dialect:demo.contract")
	);

	assert!(
		Reading.Body.Additions.iter().any(|Each| Each == "export:Demo/one")
	);

	assert!(
		Reading.Body.Unresolved.iter().any(|Each| Each == "requires:clock"),

		"unresolved requirement: {:?}",

		Reading.Body.Unresolved
	);

	assert_eq!(Reading.Body.Placement, "mlir-guard");
}

use Composite::{
	Structure::Proposal::Proposal as Proposal,
	Vocabulary::{
		Dialect::Dialect::DialectDialect as Dialect,
		Export::Export::ExportExport as Export,
	},
};

use Exchange::Recurse;
