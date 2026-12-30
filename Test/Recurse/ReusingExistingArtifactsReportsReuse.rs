//! # Exchange::Test::Recurse::ReusingExistingArtifactsReportsReuse: existing artifacts are reused
//!
//! ## Contract
//!
//! - Reusing existing dialects/exports/Atlas nodes MUST report `Reuse`, not
//!   `Additions`, and MUST report no conflicts.
//!
//! ## Limits
//!
//! - Reads the real tree's catalog and projected exports; no persistence.

/// Reusing an existing dialect and export reports reuse and no conflicts.
#[test]
fn Fn() {

	let (Dialects, Exports) = crate::Support::Current::Fn();

	let Proposal = Proposal::New(
		"proposal.reuse",

		"Reuse existing Rest schema",

		"Reuse an existing dialect and export unchanged",

		"Rest",

		vec![
			Dialects
				.iter()
				.find(|Each| Each.Name == "rest.schema")
				.expect("rest.schema dialect")
				.clone(),
		],

		vec![
			Exports
				.iter()
				.find(|Each| Each.ID == "Rest/schema")
				.expect("Rest/schema export")
				.clone(),
		],

		vec![],

		vec![],
	)
	.expect("proposal");

	let Reading =
		Recurse::Fn(&Proposal, &crate::Support::Root::Fn()).expect("recurse");

	assert_eq!(Reading.Placement, "mlir-guard");

	assert!(
		Reading.Reuse.iter().any(|Each| Each == "dialect:rest.schema"),

		"dialect is reused: {:?}",

		Reading.Reuse
	);

	assert!(
		Reading.Reuse.iter().any(|Each| Each == "export:Rest/schema"),

		"export is reused: {:?}",

		Reading.Reuse
	);

	assert!(
		Reading.Conflicts.is_empty(),

		"no conflicts: {:?}",

		Reading.Conflicts
	);

	assert_eq!(Reading.Checks.len(), 5);

	assert!(
		Reading
			.Checks
			.iter()
			.any(|Each| Each.starts_with("dialect:rest.schema:")),

		"dialect checks are listed: {:?}",

		Reading.Checks
	);

	assert!(
		Reading
			.Checks
			.iter()
			.any(|Each| Each == "export:Rest/schema:rest.schema:schema"),

		"export conformance check is listed: {:?}",

		Reading.Checks
	);

	assert_eq!(Reading.Digest.len(), 64);
}

use Composite::Structure::Proposal::Proposal::Struct as Proposal;

use Exchange::Recurse;
