//! # Exchange::Test::Exchange::Summary::Generation::GenerationSummaryMatchesTheGeneratedFile: the generated generation JSON matches
//!
//! ## Contract
//!
//! - `Generation::JSON::Fn` MUST equal the checked-in
//!   `Configuration/Generated/Generation.json`.
//!
//! ## Limits
//!
//! - Reads the real Element tree; a new Element assembly changes the counts.

/// The rendered generation summary equals the checked-in `Generation.json`.
#[test]
fn Fn() {

	let Root = crate::Support::Root::Fn();

	let Summary = Generation::Fn(&Root).expect("generation catalog");

	let Expected = Generation::JSON::Fn(&Summary);

	let At = Root
		.join("Element")
		.join("Exchange")
		.join("Configuration")
		.join("Generated")
		.join("Generation.json");

	let Actual = std::fs::read_to_string(&At)
		.expect("generated Generation.json is readable");

	assert_eq!(
		Actual,

		Expected,

		"{} is stale; run `Exchange Generation --Root <Land>`",

		At.display()
	);

	let Parsed =
		Hosted::JSON::Parse::Fn(&Actual).expect("generation JSON parses");

	assert_eq!(Parsed["schema"].as_str(), Some("Exchange/Generation"));

	assert_eq!(Parsed["counts"]["owners"].as_u64(), Some(4));

	assert_eq!(Parsed["counts"]["generators"].as_u64(), Some(40));

	assert_eq!(Parsed["counts"]["outputs"].as_u64(), Some(122));
}

use Exchange::Generation;
