//! # Exchange::Test::Exchange::Summary::Catalog::CatalogSummaryMatchesTheGeneratedFile: the generated catalog JSON matches
//!
//! ## Contract
//!
//! - `Catalog::JSON::Fn` MUST equal the checked-in
//!   `Configuration/Generated/Catalog.json`.
//!
//! ## Limits
//!
//! - Reads the real Element tree; a new Element assembly changes the counts.

/// The rendered catalog summary equals the checked-in `Catalog.json`.
#[test]
fn Fn() {

	let Root = crate::Support::Root::Fn();

	let Summary = Catalog::Fn(&Root).expect("catalog summary");

	let Expected = Catalog::JSON::Fn(&Summary);

	let At = Root
		.join("Element")
		.join("Exchange")
		.join("Configuration")
		.join("Generated")
		.join("Catalog.json");

	let Actual = std::fs::read_to_string(&At)
		.expect("generated Catalog.json is readable");

	assert_eq!(
		Actual,

		Expected,

		"{} is stale; run `Exchange Catalog --Root <Land>`",

		At.display()
	);

	let Parsed = Hosted::JSON::Parse::Fn(&Actual).expect("catalog JSON parses");

	assert_eq!(Parsed["schema"].as_str(), Some("Exchange/Catalog"));

	assert_eq!(Parsed["counts"]["assemblies"].as_u64(), Some(12));

	assert_eq!(Parsed["counts"]["materials"].as_u64(), Some(79));

	assert_eq!(Parsed["counts"]["exports"].as_u64(), Some(110));
}

use Exchange::Catalog;
