//! # Exchange::Test::Recurse: reverse-projecting candidates into the codebase
//!
//! ## Contract
//!
//! - Reusing existing dialects/exports/manifest nodes MUST report `Reuse`, not
//!   `New`, and MUST not report conflicts.
//! - A same-name dialect with a different definition MUST report `Conflict`; a
//!   new export reusing an existing dialect/operation under another id MUST
//!   report `Overlap`.
//! - A candidate export with an unresolved requirement MUST report it; new
//!   state-machine/wiring/family nodes MUST classify the target accordingly.
//!
//! ## Limits
//!
//! - Reads the real tree's catalog, exports, Store families and Element
//!   manifests; no full file Atlas scan and no persistence.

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

use std::path::{Path, PathBuf};

use Composite::{Candidate::Candidate, Dialect::Dialect, Export::Export};
use Exchange::{Dialects, Project, Recurse, Scan};

/// The Land workspace root from the Element's manifest directory.
fn Root() -> PathBuf { Path::new(env!("CARGO_MANIFEST_DIR")).join("../..") }

/// The current dialects and exports.
fn Current() -> (Vec<Dialect>, Vec<Export>) {
	let Root = Root();

	let Declarations = Scan::Fn(&Root).expect("scan");

	let Dialects = Dialects::All(&Declarations, &Root).expect("dialects");

	let Exports = Project::Fn(&Declarations, &Root).expect("exports");

	(Dialects, Exports)
}

#[test]
fn Reusing_Existing_Artifacts_Reports_Reuse() {
	let (Dialects, Exports) = Current();

	let Dialect = Dialects
		.iter()
		.find(|Each| Each.Name == "rest.schema")
		.expect("rest.schema dialect")
		.clone();

	let Export = Exports
		.iter()
		.find(|Each| Each.ID == "Rest/schema")
		.expect("Rest/schema export")
		.clone();

	let Candidate = Candidate::New(
		"candidate.reuse",
		"Reuse existing Rest schema",
		"Reuse an existing dialect and export unchanged",
		"Rest",
		vec![Dialect],
		vec![Export],
		vec![],
		vec![],
	)
	.expect("candidate");

	let Report = Recurse::Fn(&Candidate, &Root()).expect("recurse");

	assert_eq!(Report.Target, "mlir-guard");

	assert!(
		Report.Reuse.iter().any(|Each| Each == "dialect:rest.schema"),
		"dialect is reused: {:?}",
		Report.Reuse
	);

	assert!(
		Report.Reuse.iter().any(|Each| Each == "export:Rest/schema"),
		"export is reused: {:?}",
		Report.Reuse
	);

	assert!(
		Report.Conflicts.is_empty(),
		"no conflicts: {:?}",
		Report.Conflicts
	);

	assert_eq!(Report.Cases, 5);

	assert_eq!(Report.Digest.len(), 64);
}

#[test]
fn Conflicting_Dialect_Is_Reported() {
	let Conflicting = Dialect::New("rest.schema", "9.9", &["schema"]);

	let Candidate = Candidate::New(
		"candidate.conflict",
		"Conflicting Rest schema",
		"Declare a different rest.schema definition",
		"Rest",
		vec![Conflicting],
		vec![],
		vec![],
		vec![],
	)
	.expect("candidate");

	let Report = Recurse::Fn(&Candidate, &Root()).expect("recurse");

	assert!(
		Report.Conflicts.iter().any(|Each| Each == "dialect:rest.schema"),
		"conflict is reported: {:?}",
		Report.Conflicts
	);
}

#[test]
fn New_Export_With_Unresolved_Requirement_Is_Reported() {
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

	let Candidate = Candidate::New(
		"candidate.new",
		"New Demo contract",
		"Add a new dialect and export requiring clock",
		"Demo",
		vec![Dialect],
		vec![Export],
		vec![],
		vec![],
	)
	.expect("candidate");

	let Report = Recurse::Fn(&Candidate, &Root()).expect("recurse");

	assert!(Report.New.iter().any(|Each| Each == "dialect:demo.contract"));

	assert!(Report.New.iter().any(|Each| Each == "export:Demo/one"));

	assert!(
		Report.Unresolved.iter().any(|Each| Each == "requires:clock"),
		"unresolved requirement: {:?}",
		Report.Unresolved
	);

	assert_eq!(Report.Target, "mlir-guard");
}

#[test]
fn Existing_Manifest_Node_Is_Reused_And_Classified() {
	let Manifests = Exchange::Atlas::Manifests(&Root()).expect("manifests");

	let Watch = Manifests
		.iter()
		.find(|Each| Each.ID == "Rest.Watch")
		.expect("Rest.Watch manifest node")
		.clone();

	let Candidate = Candidate::New(
		"candidate.watch",
		"Reuse Watch machine",
		"Reuse the existing Watch state machine node",
		"Rest",
		vec![],
		vec![],
		vec![Watch],
		vec![],
	)
	.expect("candidate");

	let Report = Recurse::Fn(&Candidate, &Root()).expect("recurse");

	assert!(
		Report.Reuse.iter().any(|Each| Each == "node:Rest.Watch"),
		"manifest node is reused: {:?}",
		Report.Reuse
	);

	assert_eq!(Report.Target, "state-machine");
}

#[test]
fn New_Wiring_Node_Is_Classified_As_Component() {
	let Node = Composite::Atlas::Node::New(
		"Land/Element/Mountain/Wiring/NewTile",
		"Wiring",
		Some("Land/Element/Mountain"),
		&[("name", "NewTile")],
	);

	let Candidate = Candidate::New(
		"candidate.wiring",
		"New wiring tile",
		"Add a new wiring graph node",
		"Mountain",
		vec![],
		vec![],
		vec![Node],
		vec![],
	)
	.expect("candidate");

	let Report = Recurse::Fn(&Candidate, &Root()).expect("recurse");

	assert!(
		Report
			.New
			.iter()
			.any(|Each| Each == "node:Land/Element/Mountain/Wiring/NewTile")
	);

	assert_eq!(Report.Target, "mlir-component");
}

#[test]
fn Store_Family_Node_Is_Reused_And_Classified() {
	let Nodes = Exchange::Atlas::Store_Family_Nodes();

	let Export_Family = Nodes
		.iter()
		.find(|Each| Each.ID == "Land/Substrate/Store/Catalog/Family/Export")
		.expect("Store Export family")
		.clone();

	let Candidate = Candidate::New(
		"candidate.family",
		"Reuse Store Export family",
		"Reuse an existing Store family node",
		"Store",
		vec![],
		vec![],
		vec![Export_Family],
		vec![],
	)
	.expect("candidate");

	let Report = Recurse::Fn(&Candidate, &Root()).expect("recurse");

	assert!(
		Report.Reuse.iter().any(|Each| {
			Each == "node:Land/Substrate/Store/Catalog/Family/Export"
		}),
		"family node is reused: {:?}",
		Report.Reuse
	);

	assert_eq!(Report.Target, "store-family");
}
