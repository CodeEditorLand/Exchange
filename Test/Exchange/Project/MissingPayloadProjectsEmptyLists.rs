//! # Exchange::Test::Exchange::Project::MissingPayloadProjectsEmptyLists: absent EXPORTS projects empty lists
//!
//! ## Contract
//!
//! - A custom dialect operation without an `EXPORTS` record projects with empty
//!   inputs, outputs, requires and provides.
//!
//! ## Limits
//!
//! - Writes a scratch tree under the system temp directory and removes it.

/// An operation without an `EXPORTS` record projects with empty lists.
#[test]
fn Fn() {

	let Root = std::env::temp_dir()
		.join(format!("land-exchange-missing-{}", std::process::id()));

	let _ = std::fs::remove_dir_all(&Root);

	let Path = Root
		.join("Element")
		.join("Fake")
		.join("Configuration")
		.join("Source")
		.join("Export.rs");

	std::fs::create_dir_all(Path.parent().expect("scratch parent"))
		.expect("create scratch");

	std::fs::write(
		&Path,

		"pub const DIALECT:&str = \"fake.dialect@0.1|alpha\";\n",
	)
	.expect("write scratch");

	let Exports = Project::Fn(&[], &Root).expect("project");

	assert_eq!(Exports.len(), 1);

	assert_eq!(Exports[0].ID, "Fake/alpha");

	assert!(Exports[0].Inputs.is_empty());

	assert!(Exports[0].Outputs.is_empty());

	assert!(Exports[0].Requires.is_empty());

	assert!(Exports[0].Provides.is_empty());

	let _ = std::fs::remove_dir_all(&Root);
}

use Exchange::Project;
