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

	let Proposal = Proposal::New::Fn(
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

	assert_eq!(Reading.Body.Placement, "mlir-guard");

	assert!(
		Reading.Body.Reuse.iter().any(|Each| Each == "dialect:rest.schema"),

		"dialect is reused: {:?}",

		Reading.Body.Reuse
	);

	assert!(
		Reading.Body.Reuse.iter().any(|Each| Each == "export:Rest/schema"),

		"export is reused: {:?}",

		Reading.Body.Reuse
	);

	assert!(
		Reading.Body.Conflicts.is_empty(),

		"no conflicts: {:?}",

		Reading.Body.Conflicts
	);

	assert_eq!(Reading.Body.Checks.len(), 5);

	assert!(
		Reading
			.Body
			.Checks
			.iter()
			.any(|Each| Each.starts_with("dialect:rest.schema:")),

		"dialect checks are listed: {:?}",

		Reading.Body.Checks
	);

	assert!(
		Reading
			.Body
			.Checks
			.iter()
			.any(|Each| Each == "export:Rest/schema:rest.schema:schema"),

		"export conformance check is listed: {:?}",

		Reading.Body.Checks
	);

	assert_eq!(Reading.Body.Digest.len(), 64);
}

use Composite::Structure::Proposal::Proposal as Proposal;

use Exchange::Recurse;
