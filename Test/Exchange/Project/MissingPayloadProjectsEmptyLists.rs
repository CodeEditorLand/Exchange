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

	let Root = TestSupport::Scratch::Dir::Fn("land-exchange-missing", "tree");

	TestSupport::Scratch::Write::Fn(
		&Root,

		"Element/Fake/Configuration/Source/Export.rs",

		"pub const DIALECT:&str = \"fake.dialect@0.1|alpha\";\n",
	);

	let Exports = Project::Fn(&[], &Root).expect("project");

	assert_eq!(Exports.len(), 1);

	assert_eq!(Exports[0].ID, "Fake/alpha");

	assert!(Exports[0].Inputs.is_empty());

	assert!(Exports[0].Outputs.is_empty());

	assert!(Exports[0].Requires.is_empty());

	assert!(Exports[0].Provides.is_empty());

	TestSupport::Scratch::Clean::Fn(&Root);
}

use Exchange::Project;
