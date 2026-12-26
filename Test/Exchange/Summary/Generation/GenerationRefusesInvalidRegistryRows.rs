//! # Exchange::Test::Exchange::Summary::Generation::GenerationRefusesInvalidRegistryRows: invalid registry rows are refused
//!
//! ## Contract
//!
//! - `Generation::Fn` MUST refuse a duplicate generator id, a duplicate output,
//!   an unknown owner, a foreign output path and an unknown status.
//!
//! ## Limits
//!
//! - Writes scratch trees under the system temp directory and removes them.

/// Invalid generation registry rows are refused with a specific message.
#[test]
fn Fn() {

	let Assembly = "Element/Maintain/Configuration/Source/Assembly.rs";

	let Owner = "{\"Name\":\"Maintain\",\"Root\":\"Element/Maintain\",\"Provides\":[\"Codegen\"]}";

	let Root = crate::Support::GenerationScratch::Fn(
		"duplicate-id",

		&format!(
			"{{\"Schema\":\"Land.Generation/1\",\"Owners\":[{Owner}],\"Generators\":[{{\"ID\":\"Maintain.Dup\",\"Owner\":\"Maintain\",\"Producer\":\"Maintain\",\"Source\":\"{Assembly}\",\"Status\":\"Legacy\",\"Outputs\":[]}},{{\"ID\":\"Maintain.Dup\",\"Owner\":\"Maintain\",\"Producer\":\"Maintain\",\"Source\":\"{Assembly}\",\"Status\":\"Legacy\",\"Outputs\":[]}}]}}"
		),
	);

	let Error = Generation::Fn(&Root).expect_err("duplicate id is refused");

	assert!(Error.contains("declared twice"), "unexpected error: {Error}");

	let _ = std::fs::remove_dir_all(&Root);

	let Root = crate::Support::GenerationScratch::Fn(
		"duplicate-output",

		&format!(
			"{{\"Schema\":\"Land.Generation/1\",\"Owners\":[{Owner}],\"Generators\":[{{\"ID\":\"Maintain.One\",\"Owner\":\"Maintain\",\"Producer\":\"Maintain\",\"Source\":\"{Assembly}\",\"Status\":\"Legacy\",\"Outputs\":[\"Element/Maintain/Out.rs\"]}},{{\"ID\":\"Maintain.Two\",\"Owner\":\"Maintain\",\"Producer\":\"Maintain\",\"Source\":\"{Assembly}\",\"Status\":\"Legacy\",\"Outputs\":[\"Element/Maintain/Out.rs\"]}}]}}"
		),
	);

	let Error = Generation::Fn(&Root).expect_err("duplicate output is refused");

	assert!(Error.contains("two producers"), "unexpected error: {Error}");

	let _ = std::fs::remove_dir_all(&Root);

	let Root = crate::Support::GenerationScratch::Fn(
		"unknown-owner",

		&format!(
			"{{\"Schema\":\"Land.Generation/1\",\"Owners\":[{Owner}],\"Generators\":[{{\"ID\":\"Maintain.Row\",\"Owner\":\"Unknown\",\"Producer\":\"Maintain\",\"Source\":\"{Assembly}\",\"Status\":\"Legacy\",\"Outputs\":[]}}]}}"
		),
	);

	let Error = Generation::Fn(&Root).expect_err("unknown owner is refused");

	assert!(Error.contains("unknown owner"), "unexpected error: {Error}");

	let _ = std::fs::remove_dir_all(&Root);

	let Root = crate::Support::GenerationScratch::Fn(
		"bad-output",

		&format!(
			"{{\"Schema\":\"Land.Generation/1\",\"Owners\":[{Owner}],\"Generators\":[{{\"ID\":\"Maintain.Row\",\"Owner\":\"Maintain\",\"Producer\":\"Maintain\",\"Source\":\"{Assembly}\",\"Status\":\"Legacy\",\"Outputs\":[\"Elsewhere/Out.rs\"]}}]}}"
		),
	);

	let Error = Generation::Fn(&Root).expect_err("foreign output is refused");

	assert!(Error.contains("is not under"), "unexpected error: {Error}");

	let _ = std::fs::remove_dir_all(&Root);

	let Root = crate::Support::GenerationScratch::Fn(
		"bad-status",

		&format!(
			"{{\"Schema\":\"Land.Generation/1\",\"Owners\":[{Owner}],\"Generators\":[{{\"ID\":\"Maintain.Row\",\"Owner\":\"Maintain\",\"Producer\":\"Maintain\",\"Source\":\"{Assembly}\",\"Status\":\"Bogus\",\"Outputs\":[]}}]}}"
		),
	);

	let Error = Generation::Fn(&Root).expect_err("unknown status is refused");

	assert!(Error.contains("unknown Status"), "unexpected error: {Error}");

	let _ = std::fs::remove_dir_all(&Root);
}

use Exchange::Generation;
