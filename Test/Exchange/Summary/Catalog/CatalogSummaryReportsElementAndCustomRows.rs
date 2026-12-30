//! # Exchange::Test::Exchange::Summary::Catalog::CatalogSummaryReportsElementAndCustomRows: the catalog reports Element and custom-dialect rows
//!
//! ## Contract
//!
//! - `Catalog::Fn` MUST summarize the real tree with one row per Element
//!   assembly and one row per custom `EXPORTS` payload; the summary counts are
//!   derived from those rows, never pinned here.
//!
//! ## Limits
//!
//! - Reads the real Element tree; a new Element assembly adds rows rather than
//!   breaking a count pin.

/// The catalog summary reports the Element and custom-dialect rows.
#[test]
fn Fn() {

	let Summary =
		Catalog::Fn(&crate::Support::Root::Fn()).expect("catalog summary");

	assert_eq!(Summary.Unresolved_Keys, vec!["clock", "filesystem", "socket"]);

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
