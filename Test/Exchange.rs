//! # Exchange::Test::Exchange: declaration scan, projection, resolution and publish
//!
//! ## Contract
//!
//! - `Declare::Fn` MUST read one `Element_Assembly!` declaration from source.
//! - `Scan::Fn` MUST return every Element assembly under the Land root.
//! - `Project::Fn` MUST produce unique, valid `Composite::Export` records for
//!   every capability and material.
//! - `Resolve::Fn` MUST report `clock`, `filesystem` and `socket` as the only
//!   unresolved keys.
//! - `Publish::Fn` MUST write the records to a scratch store and read them
//!   back.
//!
//! ## Limits
//!
//! - Reads the real Element tree; a new Element assembly changes the counts.
//! - The publish test uses a scratch store under the system temp directory.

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

use Exchange::{Declare, Project, Publish, Resolve, Scan};

/// The Land workspace root from the Element's manifest directory.
fn Root() -> PathBuf { Path::new(env!("CARGO_MANIFEST_DIR")).join("../..") }

#[test]
fn Declare_Reads_Air_Assembly() {
	let Path = Root()
		.join("Element")
		.join("Air")
		.join("Configuration")
		.join("Source")
		.join("Assembly.rs");

	let Declaration = Declare::Fn(&Path).expect("Air declaration");

	assert_eq!(Declaration.Element, "Air");

	assert_eq!(Declaration.Materials.len(), 8);

	assert_eq!(Declaration.Requires, vec!["clock", "socket"]);

	assert_eq!(Declaration.Provides, vec!["daemon"]);
}

#[test]
fn Scan_Reads_All_Element_Assemblies() {
	let Declarations = Scan::Fn(&Root()).expect("scan");

	assert_eq!(Declarations.len(), 12);

	for Name in ["Air", "Cache", "Exchange", "Mist", "Rest", "Vine"] {
		assert!(
			Declarations.iter().any(|Each| Each.Element == Name),
			"Element `{Name}` is scanned"
		);
	}
}

#[test]
fn Project_Produces_Valid_Unique_Records() {
	let Declarations = Scan::Fn(&Root()).expect("scan");

	let Exports = Project::Fn(&Declarations);

	let Capabilities =
		Exports.iter().filter(|Each| Each.Kind == "Capability").count();

	let Materials =
		Exports.iter().filter(|Each| Each.Kind == "Material").count();

	assert_eq!(Capabilities, 13);

	assert_eq!(Materials, 78);

	assert_eq!(Exports.len(), 91);

	let mut Seen:BTreeSet<String> = BTreeSet::new();

	for Each in &Exports {
		Each.Check().expect("projected export checks");

		assert!(Seen.insert(Each.ID.clone()), "duplicate id `{}`", Each.ID);
	}

	let Rest = Exports
		.iter()
		.find(|Each| Each.ID == "Rest/transform")
		.expect("Rest capability");

	assert_eq!(Rest.Requires, vec!["filesystem"]);

	assert_eq!(Rest.Provides, vec!["transform"]);
}

#[test]
fn Resolve_Reports_The_Host_Requires() {
	let Declarations = Scan::Fn(&Root()).expect("scan");

	let Exports = Project::Fn(&Declarations);

	let Resolution = Resolve::Fn(&Exports);

	assert_eq!(
		Resolution.Unresolved_Keys(),
		vec!["clock", "filesystem", "socket"]
	);

	assert_eq!(Resolution.Unresolved.len(), 17);

	assert!(Resolution.Resolved.is_empty());
}

#[test]
fn Publish_Writes_And_Reads_Exports() {
	let At = std::env::temp_dir()
		.join(format!("land-exchange-{}.redb", std::process::id()));

	let _ = std::fs::remove_file(&At);

	let Declarations = Scan::Fn(&Root()).expect("scan");

	let Exports = Project::Fn(&Declarations);

	let Written = Publish::Fn(&At, &Exports).expect("publish");

	assert_eq!(Written, Exports.len());

	let Rows = Store::Export::Read(&At).expect("read");

	assert_eq!(Rows.len(), Exports.len());

	let _ = std::fs::remove_file(&At);
}
