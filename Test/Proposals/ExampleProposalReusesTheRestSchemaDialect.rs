//! # Exchange::Test::Proposals::ExampleProposalReusesTheRestSchemaDialect: the example reuses rest.schema
//!
//! ## Contract
//!
//! - The checked-in example proposal reuses the `rest.schema` dialect and is
//!   placed as `mlir-guard`.
//!
//! ## Limits
//!
//! - Reads the checked-in `Element/Exchange/Proposal` directory; no store or
//!   lifecycle is exercised.

use Exchange::Recurse;

/// The checked-in example proposal reuses the Rest schema dialect.
#[test]
fn Fn() {
	let Root = crate::Support::Root::Fn();

	let Proposals = Recurse::Proposals::Fn(&Root).expect("proposal directory");

	let Example = Proposals
		.iter()
		.find(|Each| Each.ID == "proposal.rest.schema")
		.expect("example proposal");

	let Reading = Recurse::Fn(Example, &Root).expect("reading");

	assert_eq!(Reading.Placement, "mlir-guard");

	assert!(Reading.Reuse.iter().any(|Each| Each == "dialect:rest.schema"));
}
