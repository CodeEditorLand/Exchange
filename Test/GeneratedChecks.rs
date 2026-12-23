//! # Exchange::Test::GeneratedChecks: checks generated from the current codebase
//!
//! ## Contract
//!
//! - `Checks::Dialect_Compatibility` MUST produce four checks per scanned
//!   dialect (self, minor bump, patch bump, major bump), and every check's
//!   actual `Compatible_With` result MUST equal the independent expectation.
//! - `Checks::Export_Conformance` MUST produce one check per projected export
//!   and every check MUST name a declared dialect and operation.
//! - `Checks::Coverage` MUST pass for the real tree; every dialect and export
//!   is covered without hand-written per-item assertions.
//!
//! ## Limits
//!
//! - Reads the real Element tree; counts change when declarations change.
//! - Expected compatibility values are the documented version rule.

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

use Exchange::{Checks, Dialects, Project, Scan};

/// The Land workspace root from the Element's manifest directory.
fn Root() -> PathBuf { Path::new(env!("CARGO_MANIFEST_DIR")).join("../..") }

#[test]
fn Generated_Compatibility_Checks_Cover_Every_Dialect() {
	let Declarations = Scan::Fn(&Root()).expect("scan");

	let Catalog = Dialects::All(&Declarations, &Root()).expect("catalog");

	let Checks = Checks::Dialect_Compatibility(&Catalog);

	assert_eq!(Checks.len(), Catalog.len() * 4);

	let mut Seen:BTreeSet<String> = BTreeSet::new();

	for Check in &Checks {
		Seen.insert(Check.Dialect.clone());

		assert_eq!(
			Check.Consumer.Compatible_With(&Check.Provider),
			Check.Expected,
			"{}: {} vs {}",
			Check.Dialect,
			Check.Consumer.Text(),
			Check.Provider.Text()
		);
	}

	assert_eq!(Seen.len(), Catalog.len());

	for Each in &Catalog {
		let Count =
			Checks.iter().filter(|Check| Check.Dialect == Each.Name).count();

		assert_eq!(
			Count, 4,
			"dialect `{}` has four generated checks",
			Each.Name
		);
	}
}

#[test]
fn Generated_Conformance_Checks_Cover_Every_Export() {
	let Declarations = Scan::Fn(&Root()).expect("scan");

	let Catalog = Dialects::All(&Declarations, &Root()).expect("catalog");

	let Exports = Project::Fn(&Declarations, &Root()).expect("project");

	let Checks = Checks::Export_Conformance(&Exports);

	assert_eq!(Checks.len(), Exports.len());

	let mut Seen:BTreeSet<String> = BTreeSet::new();

	for Check in &Checks {
		assert!(
			Seen.insert(Check.ID.clone()),
			"duplicate check `{}`",
			Check.ID
		);

		let Found = Catalog
			.iter()
			.find(|Each| Each.Name == Check.Dialect)
			.unwrap_or_else(|| {
				panic!(
					"export `{}` names unknown dialect `{}`",
					Check.ID, Check.Dialect
				)
			});

		assert!(
			Found.Has(&Check.Operation),
			"export `{}` operation `{}` is declared",
			Check.ID,
			Check.Operation
		);
	}

	assert_eq!(Seen.len(), Exports.len());

	Checks::Coverage(&Catalog, &Exports)
		.expect("generated checks cover the tree");
}
