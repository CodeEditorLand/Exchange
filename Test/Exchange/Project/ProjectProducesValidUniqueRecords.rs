//! # Exchange::Test::Exchange::Project::ProjectProducesValidUniqueRecords: projected exports are valid and unique
//!
//! ## Contract
//!
//! - `Project::Fn` MUST produce unique, valid
//!   `Composite::Vocabulary::Export::Export::ExportExport` records for every
//!   capability and material.
//!
//! ## Limits
//!
//! - Reads the real Element tree; counts change when declarations change.

/// `Project::Fn` produces unique, valid export records for every capability
/// and material.
#[test]
fn Fn() {

	let Declarations = Scan::Fn(&crate::Support::Root::Fn()).expect("scan");

	let Exports = Project::Fn(&Declarations, &crate::Support::Root::Fn())
		.expect("project");

	let Capabilities =
		Exports
			.iter()
			.filter(|Each| {
				Each.Operation == Operation::Enum::Capability.As_Str()
			})
			.count();

	let Materials =
		Exports
			.iter()
			.filter(|Each| {
				Each.Operation == Operation::Enum::Material.As_Str()
			})
			.count();

	assert_eq!(Capabilities, 13);

	assert_eq!(Materials, 79);

	assert_eq!(Exports.len(), 107);

	let Assembly_Exports = Capabilities + Materials;

	assert_eq!(Assembly_Exports, 92);

	assert_eq!(Exports.len().saturating_sub(Assembly_Exports), 15);

	let mut Seen:BBTreeSet<String> = BBTreeSet::new();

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

	assert_eq!(Rest.Dialect, "rest.assembly");

	assert_eq!(Rest.Operation, Operation::Enum::Capability.As_Str());

	let Schema = Exports
		.iter()
		.find(|Each| Each.ID == "Rest/schema")
		.expect("Rest schema operation");

	assert_eq!(Schema.Dialect, "rest.schema");

	assert_eq!(Schema.Operation, "schema");

	assert_eq!(Schema.Schema, "Composite/Dialect");

	assert_eq!(Schema.Inputs, vec!["rest.request"]);

	assert_eq!(Schema.Outputs, vec!["rest.schema"]);

	assert_eq!(Schema.Requires, vec!["filesystem"]);

	assert_eq!(Schema.Provides, vec!["rest-schema"]);

	let Cocoon = Exports
		.iter()
		.find(|Each| Each.ID == "Cocoon/protocol")
		.expect("Cocoon protocol operation");

	assert_eq!(Cocoon.Dialect, "cocoon.ext-host");

	assert_eq!(Cocoon.Inputs, vec!["cocoon.protocol"]);

	assert_eq!(Cocoon.Outputs, vec!["cocoon.protocol"]);

	assert_eq!(Cocoon.Requires, vec!["socket"]);

	assert_eq!(Cocoon.Provides, vec!["cocoon-protocol"]);

	for ID in [
		"Rest/schema",

		"Common/contract",

		"Cocoon/protocol",

		"Sky/channel",

		"Wind/route",

		"Worker/telemetry",
	] {
		let Each = Exports
			.iter()
			.find(|Each| Each.ID == ID)
			.unwrap_or_else(|| panic!("custom operation `{ID}` is projected"));

		assert!(!Each.Inputs.is_empty(), "`{ID}` declares inputs");

		assert!(!Each.Outputs.is_empty(), "`{ID}` declares outputs");

		assert!(!Each.Requires.is_empty(), "`{ID}` declares requires");

		assert!(!Each.Provides.is_empty(), "`{ID}` declares provides");
	}
}


use Exchange::{Project, Scan};

use bbtree::unsync::BBTreeSet;

use Composite::Vocabulary::Dialect::Operation::DialectOperation as Operation;
