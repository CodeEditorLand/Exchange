//! # Exchange::Test::Exchange::Declare::DeclareReadsCustomPayloads: custom EXPORTS payloads are read
//!
//! ## Contract
//!
//! - `Declare::Exports::Fn` MUST read one `EXPORTS` constant from Rust and
//!   TypeScript custom dialect files.
//!
//! ## Limits
//!
//! - Reads the real Rest `Export.rs` and Cocoon `Export.ts` files.

/// `Declare::Exports::Fn` reads the Rest and Cocoon payload declarations.
#[test]
fn Fn() {

	let Root = crate::Support::Root::Fn();

	let Rest = Declare::Exports::Fn(
		&Root
			.join("Element")
			.join("Rest")
			.join("Configuration")
			.join("Source")
			.join("Export.rs"),
	)
	.expect("Rest payloads");

	assert_eq!(Rest.len(), 2);

	assert!(Rest[0].Validate().is_ok());

	assert_eq!(Rest[0].NoticeID, "schema");

	assert_eq!(Rest[0].Body.Operation, "schema");

	assert_eq!(Rest[0].Body.Inputs, vec!["rest.request"]);

	assert_eq!(Rest[0].Body.Outputs, vec!["rest.schema"]);

	assert_eq!(Rest[0].Body.Requires, vec!["filesystem"]);

	assert_eq!(Rest[0].Body.Provides, vec!["rest-schema"]);

	let Cocoon = Declare::Exports::Fn(
		&Root.join("Element").join("Cocoon").join("Source").join("Export.ts"),
	)
	.expect("Cocoon payloads");

	assert_eq!(Cocoon.len(), 3);

	assert_eq!(Cocoon[0].Body.Operation, "protocol");

	assert_eq!(Cocoon[0].Body.Provides, vec!["cocoon-protocol"]);
}

use Exchange::Declare;
