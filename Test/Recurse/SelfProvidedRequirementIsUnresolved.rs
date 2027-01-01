//! # Exchange::Test::Recurse::SelfProvidedRequirementIsUnresolved: self-provides never resolve a requirement
//!
//! ## Contract
//!
//! - A proposal export requiring a key that only it provides MUST report
//!   `requires:<key>` as unresolved.
//! - A requirement provided by another export in the same proposal MUST resolve
//!   and MUST NOT be reported.
//!
//! ## Limits
//!
//! - Reads the real tree's catalog and projected exports; no persistence.

/// A self-provided requirement is unresolved; a sibling-provided one resolves.
#[test]
fn Fn() {

	let Proposal = Proposal::New::Fn(
		"proposal.self",

		"Self and sibling requirements",

		"Check that an export never resolves its own Provides",

		"Demo",

		vec![Dialect::New("demo.contract", "0.1", &["self", "other"])],

		vec![
			Export::New(
				"Demo/self",

				"Demo",

				"demo.contract",

				"self",

				"Composite/Dialect",

				"0.1",

				&[],

				&[],

				&["self-key", "shared"],

				&["self-key"],

				"Element/Demo/Configuration/Source/Export.rs",
			),

			Export::New(
				"Demo/other",

				"Demo",

				"demo.contract",

				"other",

				"Composite/Dialect",

				"0.1",

				&[],

				&[],

				&[],

				&["shared"],

				"Element/Demo/Configuration/Source/Export.rs",
			),
		],

		vec![],

		vec![],
	)
	.expect("proposal");

	let Reading =
		Recurse::Fn(&Proposal, &crate::Support::Root::Fn()).expect("recurse");

	assert!(
		Reading.Body.Unresolved.iter().any(|Each| Each == "requires:self-key"),

		"self-provided requirement must be unresolved: {:?}",

		Reading.Body.Unresolved
	);

	assert!(
		!Reading.Body.Unresolved.iter().any(|Each| Each == "requires:shared"),

		"a sibling export provides shared: {:?}",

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
