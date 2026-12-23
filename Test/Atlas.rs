//! # Exchange::Test::Atlas: the codebase ingested into one nested graph
//!
//! ## Contract
//!
//! - `Atlas::Fn` MUST walk the real tree into Directory/File/Declaration nodes,
//!   add the Exchange dialect/export catalog and `Land/Self`, and pass
//!   `Composite::Atlas::Atlas::Check`.
//! - The atlas MUST contain Exchange's own sources (self-representation) and
//!   its catalog nodes.
//! - Two builds MUST have the same digest and `Text`/`Parse` MUST round-trip.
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

use std::path::{Path, PathBuf};

use Composite::Atlas::Atlas as Model;
use Exchange::Atlas;

/// The Land workspace root from the Element's manifest directory.
fn Root() -> PathBuf { Path::new(env!("CARGO_MANIFEST_DIR")).join("../..") }

#[test]
fn Atlas_Ingests_The_Tree_And_Itself() {
	let Each = Atlas::Fn(&Root()).expect("atlas");

	Each.Check().expect("atlas checks");

	assert!(Each.Count() > 500, "atlas has the whole tree: {}", Each.Count());

	assert!(Each.Find("Land").is_some());

	assert!(
		Each.Find("Land/Element/Exchange/Configuration/Source/Atlas.rs")
			.is_some(),
		"the ingestor is represented"
	);

	assert!(
		Each.Find("Land/Element/Exchange/Configuration/Source/Cases.rs")
			.is_some(),
		"the case generator is represented"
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
		Each.Depth("Land/Element/Exchange/Catalog/Dialect/rest.assembly")
			.unwrap_or(0)
			>= 5
	);
}

#[test]
fn Atlas_Is_Deterministic_And_Round_Trips() {
	let First = Atlas::Fn(&Root()).expect("first atlas");

	let Second = Atlas::Fn(&Root()).expect("second atlas");

	assert_eq!(First.Digest, Second.Digest);

	let Parsed = Model::Parse(&First.Text()).expect("parse atlas");

	assert_eq!(First, Parsed);
}
