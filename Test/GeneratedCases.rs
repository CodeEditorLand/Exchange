//! # Exchange::Test::GeneratedCases: cases generated from the current codebase
//!
//! ## Contract
//!
//! - `Cases::Dialect_Compatibility` MUST produce four cases per scanned dialect
//!   (self, minor bump, patch bump, major bump), and every case's actual
//!   `Compatible_With` result MUST equal the independent expectation.
//! - `Cases::Export_Conformance` MUST produce one case per projected export and
//!   every case MUST name a declared dialect and operation.
//! - `Cases::Coverage` MUST pass for the real tree; every dialect and export is
//!   covered without hand-written per-item assertions.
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

use Exchange::{Cases, Dialects, Project, Scan};

/// The Land workspace root from the Element's manifest directory.
fn Root() -> PathBuf { Path::new(env!("CARGO_MANIFEST_DIR")).join("../..") }

#[test]
fn Generated_Compatibility_Cases_Cover_Every_Dialect() {
	let Declarations = Scan::Fn(&Root()).expect("scan");

	let Catalog = Dialects::All(&Declarations, &Root()).expect("catalog");

	let Cases = Cases::Dialect_Compatibility(&Catalog);

	assert_eq!(Cases.len(), Catalog.len() * 4);

	let mut Seen:BTreeSet<String> = BTreeSet::new();

	for Case in &Cases {
		Seen.insert(Case.Dialect.clone());

		assert_eq!(
			Case.Consumer.Compatible_With(&Case.Provider),
			Case.Expected,
			"{}: {} vs {}",
			Case.Dialect,
			Case.Consumer.Text(),
			Case.Provider.Text()
		);
	}

	assert_eq!(Seen.len(), Catalog.len());

	for Each in &Catalog {
		let Count =
			Cases.iter().filter(|Case| Case.Dialect == Each.Name).count();

		assert_eq!(
			Count, 4,
			"dialect `{}` has four generated cases",
			Each.Name
		);
	}
}

#[test]
fn Generated_Conformance_Cases_Cover_Every_Export() {
	let Declarations = Scan::Fn(&Root()).expect("scan");

	let Catalog = Dialects::All(&Declarations, &Root()).expect("catalog");

	let Exports = Project::Fn(&Declarations, &Root()).expect("project");

	let Cases = Cases::Export_Conformance(&Exports);

	assert_eq!(Cases.len(), Exports.len());

	let mut Seen:BTreeSet<String> = BTreeSet::new();

	for Case in &Cases {
		assert!(Seen.insert(Case.ID.clone()), "duplicate case `{}`", Case.ID);

		let Found = Catalog
			.iter()
			.find(|Each| Each.Name == Case.Dialect)
			.unwrap_or_else(|| {
				panic!(
					"export `{}` names unknown dialect `{}`",
					Case.ID, Case.Dialect
				)
			});

		assert!(
			Found.Has(&Case.Operation),
			"export `{}` operation `{}` is declared",
			Case.ID,
			Case.Operation
		);
	}

	assert_eq!(Seen.len(), Exports.len());

	Cases::Coverage(&Catalog, &Exports)
		.expect("generated cases cover the tree");
}
