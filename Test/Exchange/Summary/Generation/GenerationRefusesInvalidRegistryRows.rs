//! # Exchange::Test::Exchange::Summary::Generation::GenerationRefusesInvalidRegistryRows: invalid registry rows are refused
//!
//! ## Contract
//!
//! - `Generation::From_Rows` MUST refuse a duplicate generator id, a duplicate
//!   output, an unknown owner, a malformed output path and an unknown status.
//!
//! ## Limits
//!
//! - Writes scratch trees under the system temp directory and removes them.

/// Invalid generation registry rows are refused with a specific message.
#[test]
fn Fn() {

	let Assembly = "Element/Maintain/Configuration/Source/Assembly.rs";

	let Owner = crate::Support::GenerationScratch::Owner(
		"Maintain",

		"Element/Maintain",

		&["Codegen"],
	);

	let Header = crate::Support::GenerationScratch::Header();

	let Root = crate::Support::GenerationScratch::Fn("duplicate-id");

	let Rows = vec![
		Header.clone(),

		Owner.clone(),

		crate::Support::GenerationScratch::Generator(
			"Maintain.Dup",

			"Maintain",

			"Maintain",

			Assembly,

			"Legacy",

			&[],
		),

		crate::Support::GenerationScratch::Generator(
			"Maintain.Dup",

			"Maintain",

			"Maintain",

			Assembly,

			"Legacy",

			&[],
		),
	];

	let Error = Generation::From_Rows(&Root, &Rows)
		.expect_err("duplicate id is refused");

	assert!(Error.contains("declared twice"), "unexpected error: {Error}");

	let _ = std::fs::remove_dir_all(&Root);

	let Root = crate::Support::GenerationScratch::Fn("duplicate-output");

	let Rows = vec![
		Header.clone(),

		Owner.clone(),

		crate::Support::GenerationScratch::Generator(
			"Maintain.One",

			"Maintain",

			"Maintain",

			Assembly,

			"Legacy",

			&["Element/Maintain/Out.rs"],
		),

		crate::Support::GenerationScratch::Generator(
			"Maintain.Two",

			"Maintain",

			"Maintain",

			Assembly,

			"Legacy",

			&["Element/Maintain/Out.rs"],
		),
	];

	let Error = Generation::From_Rows(&Root, &Rows)
		.expect_err("duplicate output is refused");

	assert!(Error.contains("two producers"), "unexpected error: {Error}");

	let _ = std::fs::remove_dir_all(&Root);

	let Root = crate::Support::GenerationScratch::Fn("unknown-owner");

	let Rows = vec![
		Header.clone(),

		Owner.clone(),

		crate::Support::GenerationScratch::Generator(
			"Maintain.Row",

			"Unknown",

			"Maintain",

			Assembly,

			"Legacy",

			&[],
		),
	];

	let Error = Generation::From_Rows(&Root, &Rows)
		.expect_err("unknown owner is refused");

	assert!(Error.contains("unknown owner"), "unexpected error: {Error}");

	let _ = std::fs::remove_dir_all(&Root);

	let Root = crate::Support::GenerationScratch::Fn("bad-output");

	let Rows = vec![
		Header.clone(),

		Owner.clone(),

		crate::Support::GenerationScratch::Generator(
			"Maintain.Row",

			"Maintain",

			"Maintain",

			Assembly,

			"Legacy",

			&["Element/../Elsewhere/Out.rs"],
		),
	];

	let Error = Generation::From_Rows(&Root, &Rows)
		.expect_err("malformed output is refused");

	assert!(
		Error.contains("empty or parent segment"),

		"unexpected error: {Error}"
	);

	let _ = std::fs::remove_dir_all(&Root);

	let Root = crate::Support::GenerationScratch::Fn("bad-status");

	let Rows = vec![
		Header,

		Owner,

		crate::Support::GenerationScratch::Generator(
			"Maintain.Row",

			"Maintain",

			"Maintain",

			Assembly,

			"Bogus",

			&[],
		),
	];

	let Error = Generation::From_Rows(&Root, &Rows)
		.expect_err("unknown status is refused");

	assert!(Error.contains("unknown Status"), "unexpected error: {Error}");

	let _ = std::fs::remove_dir_all(&Root);
}

use Exchange::Generation;
