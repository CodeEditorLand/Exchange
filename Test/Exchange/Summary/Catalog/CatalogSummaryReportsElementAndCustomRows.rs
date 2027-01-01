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

	assert!(Summary.Validate().is_ok());

	assert_eq!(Summary.NoticeID, "Exchange.Catalog");

	assert_eq!(
		Summary.Body.Unresolved_Keys,
		vec!["clock", "filesystem", "socket"]
	);

	let Rest = Summary
		.Body
		.Elements
		.iter()
		.find(|Each| Each.Body.Element == "Rest")
		.expect("Rest row");

	assert!(Rest.Validate().is_ok());

	assert_eq!(Rest.NoticeID, "Rest");

	assert_eq!(Rest.Body.Dialect, "rest.assembly");

	assert_eq!(
		Rest.Body.Source,
		"Element/Rest/Configuration/Source/Assembly.rs"
	);

	assert_eq!(Rest.Body.Requires, vec!["filesystem"]);

	assert_eq!(Rest.Body.Capabilities.len(), 1);

	assert!(Rest.Body.Capabilities[0].Validate().is_ok());

	assert_eq!(Rest.Body.Capabilities[0].Body.Key, "transform");

	assert_eq!(Rest.Body.Capabilities[0].Body.Requires, vec!["filesystem"]);

	assert!(
		Rest.Body.Materials.iter().any(|Each| {
			Each.Validate().is_ok()
				&& Each.Body.Name == "Compiler"
				&& Each.Body.Division == "Notation"
				&& Each.Body.Operation == "Convert"
				&& Each.Body.Input == "source"
				&& Each.Body.Output == "output"
		}),
		"Rest's Compiler material is a row"
	);

	let Schema = Summary
		.Body
		.Custom
		.iter()
		.find(|Each| Each.Body.Dialect == "rest.schema")
		.expect("rest.schema row");

	assert!(Schema.Validate().is_ok());

	assert_eq!(Schema.NoticeID, "Rest.rest.schema");

	assert_eq!(Schema.Body.Owner, "Rest");

	assert_eq!(Schema.Body.Version, "0.1");

	assert_eq!(
		Schema.Body.Source,
		"Element/Rest/Configuration/Source/Export.rs"
	);

	assert_eq!(Schema.Body.Operations, vec!["schema", "protocol"]);

	assert_eq!(Schema.Body.Exports.len(), 2);

	assert!(Schema.Body.Exports[0].Validate().is_ok());

	assert_eq!(Schema.Body.Exports[0].Body.Operation, "schema");

	assert_eq!(Schema.Body.Exports[0].Body.Inputs, vec!["rest.request"]);

	assert_eq!(Schema.Body.Exports[0].Body.Outputs, vec!["rest.schema"]);

	assert_eq!(Schema.Body.Exports[0].Body.Requires, vec!["filesystem"]);

	assert_eq!(Schema.Body.Exports[0].Body.Provides, vec!["rest-schema"]);

	let Cocoon = Summary
		.Body
		.Custom
		.iter()
		.find(|Each| Each.Body.Dialect == "cocoon.ext-host")
		.expect("cocoon.ext-host row");

	assert_eq!(Cocoon.Body.Owner, "Cocoon");

	assert_eq!(Cocoon.Body.Exports.len(), 3);

	assert_eq!(Cocoon.Body.Exports[0].Body.Operation, "protocol");

	assert_eq!(Cocoon.Body.Exports[0].Body.Provides, vec!["cocoon-protocol"]);
}

use Exchange::Catalog;
