//! # Exchange::Test::Exchange::Summary::Generation::GenerationAcceptsRegistryDeclaredOutputRoots: registry-declared outputs are accepted structurally
//!
//! ## Contract
//!
//! - `Generation::From_Rows` MUST validate outputs structurally only: the
//!   Maintain registry rows are the single owner of the output set, so roots
//!   outside `Element/`, `Target/` and `Documentation/` are accepted and a
//!   duplicate listed by an `Overlap` row is allowed and reported in
//!   `Summary.Body.Overlaps`.
//!
//! ## Limits
//!
//! - Writes a scratch tree under the system temp directory and removes it.

/// Registry-declared outputs outside the old Element/Target/Documentation
/// allowlist are accepted, and an allowlisted duplicate is reported.
#[test]
fn Fn() {

	let Assembly = "Element/Maintain/Configuration/Source/Assembly.rs";

	let Owner = crate::Support::GenerationScratch::Owner(
		"Maintain",

		"Element/Maintain",

		&["Codegen"],
	);

	let Header = crate::Support::GenerationScratch::Header();

	let Root = crate::Support::GenerationScratch::Fn("registry-output-roots");

	let Outputs = [
		"Substrate/Hosted/Source/Environment/Typed.rs",

		".config/land/generated/knowledge-dce/Certificate.json",

		".npmrc",

		"Element/Maintain/Out.rs",

		"Target/Knowledge.redb#DerivedCrossLanguage",

		"Documentation/Generated/BuildInfo.md",
	];

	let Rows = vec![
		Header,

		Owner,

		crate::Support::GenerationScratch::Generator(
			"Maintain.Declared",

			"Maintain",

			"Maintain",

			Assembly,

			"Legacy",

			&Outputs,
		),

		crate::Support::GenerationScratch::Generator(
			"Maintain.One",

			"Maintain",

			"Maintain",

			Assembly,

			"Legacy",

			&["Element/Synthetic/Shared.json"],
		),

		crate::Support::GenerationScratch::Generator(
			"Maintain.Two",

			"Maintain",

			"Maintain",

			Assembly,

			"Legacy",

			&["Element/Synthetic/Shared.json"],
		),

		crate::Support::GenerationScratch::Overlap(
			"Element/Synthetic/Shared.json",
		),
	];

	let Summary = Generation::From_Rows(&Root, &Rows)
		.expect("registry outputs are accepted");

	let Row = Summary
		.Body
		.Generators
		.iter()
		.find(|Each| Each.Body.ID == "Maintain.Declared")
		.expect("Maintain.Declared row");

	assert_eq!(
		Row.Body.Outputs,

		Outputs.iter().map(|Each| (*Each).to_string()).collect::<Vec<_>>()
	);

	assert_eq!(Summary.Body.Overlaps, vec!["Element/Synthetic/Shared.json"]);

	let _ = std::fs::remove_dir_all(&Root);
}

use Exchange::Generation;
