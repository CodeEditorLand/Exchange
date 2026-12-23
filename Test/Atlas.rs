//! # Exchange::Test::Atlas: the codebase ingested into one nested graph
//!
//! ## Contract
//!
//! - `Atlas::Fn` MUST walk the real tree into Directory/File/Declaration nodes,
//!   add the Exchange dialect/export catalog and `Land/Self`, and pass
//!   `Composite::Atlas::Atlas::Check`.
//! - The atlas MUST contain Exchange's own sources (self-representation) and
//!   its catalog nodes.
//! - A reversed node set MUST have the same digest and `Text`/`Parse` MUST
//!   round-trip.
//!
//! ## Limits
//!
//! - Reads the real tree; node counts grow as files grow.
//! - Structural plus declaration-level only; no semantic per-Element graph yet.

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
	path::{Path, PathBuf},
	sync::OnceLock,
};

use Composite::Atlas::Atlas as Model;
use Exchange::Atlas;

/// The Land workspace root from the Element's manifest directory.
fn Root() -> PathBuf { Path::new(env!("CARGO_MANIFEST_DIR")).join("../..") }

/// Build the atlas once for both tests.
fn Ingested() -> &'static Model {
	static ATLAS:OnceLock<Model> = OnceLock::new();

	ATLAS.get_or_init(|| Atlas::Fn(&Root()).expect("atlas"))
}

#[test]
fn Atlas_Ingests_The_Tree_And_Itself() {
	let Each = Ingested();

	Each.Check().expect("atlas checks");

	assert!(Each.Count() > 500, "atlas has the whole tree: {}", Each.Count());

	assert!(Each.Find("Land").is_some());

	assert!(
		Each.Find("Land/Element/Exchange/Configuration/Source/Atlas.rs")
			.is_some(),
		"the ingestor is represented"
	);

	assert!(
		Each.Find("Land/Element/Exchange/Configuration/Source/Checks.rs")
			.is_some(),
		"the check generator is represented"
	);

	assert!(
		Each.Find("Land/Substrate/Composite/Source/Atlas.rs").is_some(),
		"the atlas model is represented"
	);

	assert!(Each.Find("Land/Self").is_some());

	assert!(Each.Find("Land/Element/Exchange/Catalog").is_some());

	assert!(
		Each.Find("Land/Element/Exchange/Catalog/Dialect/rest.assembly")
			.is_some(),
		"Rest's assembly dialect is nested"
	);

	assert!(
		Each.Find("Land/Element/Exchange/Catalog/Export/Rest/transform")
			.is_some(),
		"Rest's capability export is nested"
	);

	assert!(
		Each.Find("Land/Substrate/Store/Catalog/Family/Export").is_some(),
		"Store families are a semantic layer"
	);

	assert!(
		Each.Find("Rest.Watch").is_some(),
		"the Watch state machine is connected to Machine.rs"
	);

	assert!(
		Each.Find("Rest.Watch.Transition.Idle.Start").is_some(),
		"Watch transitions are nested"
	);

	assert!(
		Each.Find("Mountain.Wiring").is_some(),
		"the Mountain wiring graph is connected to Wiring.rs"
	);

	assert!(
		Each.Find("Mountain.Wiring.Node.Tile").is_some(),
		"Mountain wiring nodes are nested"
	);

	assert!(
		Each.Depth("Land/Element/Exchange/Catalog/Dialect/rest.assembly")
			.unwrap_or(0)
			>= 4
	);

	let Checks = Exchange::Checks::Atlas_Checks(Each);

	assert_eq!(Checks.len(), Each.Count());

	Exchange::Checks::Atlas_Coverage(Each)
		.expect("atlas checks cover the tree");
}

#[test]
fn Atlas_Is_Order_Independent_And_Round_Trips() {
	let First = Ingested();

	let Reversed = Model::New(First.Nodes.iter().cloned().rev().collect())
		.expect("reversed atlas");

	assert_eq!(First.Digest, Reversed.Digest);

	let Parsed = Model::Parse(&First.Text()).expect("parse atlas");

	assert_eq!(First, &Parsed);
}
