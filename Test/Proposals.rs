//! # Exchange::Test::Proposals: every proposal file is read by Recurse
//!
//! ## Contract
//!
//! - `Proposals` MUST read every `Proposal/*.proposal` file in id order and
//!   refuse duplicate ids.
//! - `Read_All` MUST return one `Reading` per proposal; every reading MUST have
//!   a placement, a non-empty check list and a digest, and MUST cover the
//!   proposal id.
//! - The checked-in examples MUST include the guard, state-machine,
//!   mlir-component and store-family placements.
//!
//! ## Limits
//!
//! - Reads the checked-in `Element/Exchange/Proposal` directory; no store or
//!   lifecycle is exercised.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

use std::{
	collections::BTreeSet,
	path::{Path, PathBuf},
};

use Exchange::{Publish, Recurse};

/// The Land workspace root from the Element's manifest directory.
fn Root() -> PathBuf { Path::new(env!("CARGO_MANIFEST_DIR")).join("../..") }

#[test]
fn Every_Proposal_File_Produces_A_Reading() {
	let Root = Root();

	let Proposals = Recurse::Proposals(&Root).expect("proposal directory");

	assert!(!Proposals.is_empty(), "checked-in proposals are discovered");

	let Readings = Recurse::Read_All(&Root).expect("read all proposals");

	assert_eq!(Readings.len(), Proposals.len());

	let mut Seen:BTreeSet<String> = BTreeSet::new();

	for Reading in &Readings {
		assert!(Seen.insert(Reading.Proposal.clone()), "duplicate reading");

		assert!(!Reading.Placement.is_empty(), "placement is present");

		assert!(!Reading.Checks.is_empty(), "checks are listed");

		assert_eq!(Reading.Digest.len(), 64, "reading has a digest");
	}

	assert_eq!(Seen.len(), Proposals.len());

	let Placements:BTreeSet<&str> =
		Readings.iter().map(|Each| Each.Placement.as_str()).collect();

	for Expected in
		["mlir-guard", "state-machine", "mlir-component", "store-family"]
	{
		assert!(
			Placements.contains(Expected),
			"checked-in proposal covers `{Expected}`: {Placements:?}"
		);
	}
}

#[test]
fn Example_Proposal_Reuses_The_Rest_Schema_Dialect() {
	let Root = Root();

	let Proposals = Recurse::Proposals(&Root).expect("proposal directory");

	let Example = Proposals
		.iter()
		.find(|Each| Each.ID == "proposal.rest.schema")
		.expect("example proposal");

	let Reading = Recurse::Fn(Example, &Root).expect("reading");

	assert_eq!(Reading.Placement, "mlir-guard");

	assert!(Reading.Reuse.iter().any(|Each| Each == "dialect:rest.schema"));
}

#[test]
fn Proposals_And_Readings_Publish_And_Read_Back() {
	let Root = Root();

	let At = std::env::temp_dir()
		.join(format!("land-proposals-{}.redb", std::process::id()));

	let _ = std::fs::remove_file(&At);

	let Proposals = Recurse::Proposals(&Root).expect("proposals");

	let Readings = Recurse::Read_All(&Root).expect("readings");

	let Proposal_Rows =
		Publish::Proposals(&At, &Proposals).expect("publish proposals");

	assert_eq!(Proposal_Rows, Proposals.len());

	let Reading_Rows =
		Publish::Readings(&At, &Readings).expect("publish readings");

	assert_eq!(Reading_Rows, Readings.len());

	assert_eq!(
		Store::Proposal::Read(&At).expect("read proposals").len(),
		Proposals.len()
	);

	assert_eq!(
		Store::Reading::Read(&At).expect("read readings").len(),
		Readings.len()
	);

	let _ = std::fs::remove_file(&At);
}
