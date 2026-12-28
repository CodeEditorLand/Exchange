//! # Exchange::Test::Exchange::Summary::Catalog::CatalogSummaryPinsTheCountsAndRows: the catalog counts and rows are pinned
//!
//! ## Contract
//!
//! - `Catalog::Fn` MUST summarize the real tree with the pinned counts, one row
//!   per Element assembly and one row per custom `EXPORTS` payload.
//!
//! ## Limits
//!
//! - Reads the real Element tree; a new Element assembly changes the counts.

/// The catalog summary pins the counts and rows.
#[test]
fn Fn() {

	let Summary =
		Catalog::Fn(&crate::Support::Root::Fn()).expect("catalog summary");

	let Counts = &Summary.Counts;

	assert_eq!(Counts.Assemblies, 12);

	assert_eq!(Counts.Dialects, 19);

	assert_eq!(Counts.Capabilities, 13);

	assert_eq!(Counts.Materials, 79);

	assert_eq!(Counts.Assembly_Exports, 92);

	assert_eq!(Counts.Custom_Dialects, 7);

	assert_eq!(Counts.Custom_Operations, 18);

	assert_eq!(Counts.Exports, 110);

	assert_eq!(Counts.Unresolved, 35);

	assert_eq!(Counts.Unresolved_Assembly, 17);

	assert_eq!(Counts.Unresolved_Custom, 18);

	assert_eq!(Summary.Unresolved_Keys, vec!["clock", "filesystem", "socket"]);

	assert_eq!(Summary.Elements.len(), 12);

	assert_eq!(
		Summary
			.Elements
			.iter()
			.map(|Each| Each.Capabilities.len())
			.sum::<usize>(),

		13
	);

	assert_eq!(
		Summary.Elements.iter().map(|Each| Each.Materials.len()).sum::<usize>(),

		79
	);

	let Rest = Summary
		.Elements
		.iter()
		.find(|Each| Each.Element == "Rest")
		.expect("Rest row");

	assert_eq!(Rest.Dialect, "rest.assembly");

	assert_eq!(Rest.Source, "Element/Rest/Configuration/Source/Assembly.rs");

	assert_eq!(Rest.Requires, vec!["filesystem"]);

	assert_eq!(Rest.Capabilities.len(), 1);

	assert_eq!(Rest.Capabilities[0].Key, "transform");

	assert_eq!(Rest.Capabilities[0].Requires, vec!["filesystem"]);

	assert!(
		Rest.Materials.iter().any(|Each| {
			Each.Name == "Compiler"
				&& Each.Division == "Notation"
				&& Each.Operation == "Convert"
				&& Each.Input == "source"
				&& Each.Output == "output"
		}),

		"Rest's Compiler material is a row"
	);

	assert_eq!(Summary.Custom.len(), 7);

	assert_eq!(
		Summary.Custom.iter().map(|Each| Each.Exports.len()).sum::<usize>(),

		18
	);

	let Schema = Summary
		.Custom
		.iter()
		.find(|Each| Each.Dialect == "rest.schema")
		.expect("rest.schema row");

	assert_eq!(Schema.Owner, "Rest");

	assert_eq!(Schema.Version, "0.1");

	assert_eq!(Schema.Source, "Element/Rest/Configuration/Source/Export.rs");

	assert_eq!(Schema.Operations, vec!["schema", "protocol"]);

	assert_eq!(Schema.Exports.len(), 2);

	assert_eq!(Schema.Exports[0].Operation, "schema");

	assert_eq!(Schema.Exports[0].Inputs, vec!["rest.request"]);

	assert_eq!(Schema.Exports[0].Outputs, vec!["rest.schema"]);

	assert_eq!(Schema.Exports[0].Requires, vec!["filesystem"]);

	assert_eq!(Schema.Exports[0].Provides, vec!["rest-schema"]);

	let Cocoon = Summary
		.Custom
		.iter()
		.find(|Each| Each.Dialect == "cocoon.ext-host")
		.expect("cocoon.ext-host row");

	assert_eq!(Cocoon.Owner, "Cocoon");

	assert_eq!(Cocoon.Exports.len(), 3);

	assert_eq!(Cocoon.Exports[0].Operation, "protocol");

	assert_eq!(Cocoon.Exports[0].Provides, vec!["cocoon-protocol"]);
}

use Exchange::Catalog;
