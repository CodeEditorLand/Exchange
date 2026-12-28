//! # Exchange::Test::Exchange::Summary::Generation::GenerationSummaryValidatesTheRegistryAgainstTheScan: the registry is validated against the scan
//!
//! ## Contract
//!
//! - `Generation::Fn` MUST derive the generation catalog from
//!   `Element/Maintain/Model/Generation.json`, validate it against the Exchange
//!   assembly and custom-dialect scan and pin the owner, generator, output,
//!   status and dialect counts.
//!
//! ## Limits
//!
//! - Reads the real Element tree; a new Element assembly changes the counts.

/// The generation summary validates the registry against the scan and pins the
/// counts and rows.
#[test]
fn Fn() {

	let Summary = Generation::Fn(&crate::Support::Root::Fn())
		.expect("generation catalog");

	let Counts = &Summary.Counts;

	assert_eq!(Counts.Owners, 4);

	assert_eq!(Counts.Generators, 40);

	assert_eq!(Counts.Outputs, 122);

	assert_eq!(Counts.Registered, 13);

	assert_eq!(Counts.Migrated, 1);

	assert_eq!(Counts.Legacy, 26);

	assert_eq!(Counts.Retired, 0);

	assert_eq!(Counts.Dialects, 5);

	assert_eq!(Summary.Owners.len(), 4);

	assert_eq!(Summary.Generators.len(), 40);

	let mut IDs:BTreeSet<String> = BTreeSet::new();

	let mut Outputs:BTreeSet<String> = BTreeSet::new();

	for Row in &Summary.Generators {
		assert!(IDs.insert(Row.ID.clone()), "duplicate id `{}`", Row.ID);

		for Output in &Row.Outputs {
			assert!(
				Outputs.insert(Output.clone()),

				"duplicate output `{Output}`"
			);
		}
	}

	assert_eq!(IDs.len(), 40);

	assert_eq!(Outputs.len(), 121);

	let Common = Summary
		.Owners
		.iter()
		.find(|Each| Each.Name == "Common")
		.expect("Common owner");

	assert_eq!(Common.Root, "Element/Common");

	assert_eq!(Common.Provides, vec!["DTO"]);

	assert_eq!(Common.Dialects, vec!["common.assembly", "common.contract"]);

	assert_eq!(Common.Generators, 0);

	let Exchange = Summary
		.Owners
		.iter()
		.find(|Each| Each.Name == "Exchange")
		.expect("Exchange owner");

	assert_eq!(Exchange.Dialects, vec!["exchange.assembly"]);

	assert_eq!(Exchange.Generators, 2);

	let Maintain = Summary
		.Owners
		.iter()
		.find(|Each| Each.Name == "Maintain")
		.expect("Maintain owner");

	assert_eq!(Maintain.Dialects, vec!["maintain.assembly"]);

	assert_eq!(Maintain.Generators, 33);

	let Water = Summary
		.Owners
		.iter()
		.find(|Each| Each.Name == "Water")
		.expect("Water owner");

	assert_eq!(Water.Dialects, vec!["water.parity"]);

	assert_eq!(Water.Generators, 5);

	let Catalog = Summary
		.Generators
		.iter()
		.find(|Each| Each.ID == "Exchange.Catalog")
		.expect("Exchange.Catalog row");

	assert_eq!(Catalog.Owner, "Exchange");

	assert_eq!(Catalog.Producer, "Exchange::Catalog::Write");

	assert_eq!(
		Catalog.Source,

		"Element/Exchange/Configuration/Source/Catalog.rs"
	);

	assert_eq!(Catalog.Status, "Registered");

	assert_eq!(
		Catalog.Outputs,

		vec!["Element/Exchange/Configuration/Generated/Catalog.json"]
	);

	let Generation_Row = Summary
		.Generators
		.iter()
		.find(|Each| Each.ID == "Exchange.Generation")
		.expect("Exchange.Generation row");

	assert_eq!(Generation_Row.Owner, "Exchange");

	assert_eq!(Generation_Row.Producer, "Exchange::Generation::Write");

	assert_eq!(
		Generation_Row.Source,

		"Element/Exchange/Configuration/Source/Generation.rs"
	);

	assert_eq!(Generation_Row.Status, "Registered");

	assert_eq!(
		Generation_Row.Outputs,

		vec!["Element/Exchange/Configuration/Generated/Generation.json"]
	);

	let DTO = Summary
		.Generators
		.iter()
		.find(|Each| Each.ID == "Maintain.Codegen.DTO")
		.expect("Maintain.Codegen.DTO row");

	assert_eq!(DTO.Owner, "Maintain");

	assert_eq!(DTO.Producer, "Maintain Codegen DTO");

	assert_eq!(
		DTO.Source,

		"Element/Maintain/Configuration/Source/Codegen/Generator/DTO/Fn.rs"
	);

	assert_eq!(DTO.Status, "Migrated");

	assert_eq!(
		DTO.Outputs,

		vec![
			"Element/Sky/Source/Generated/DTO",

			"Element/Mountain/Configuration/Generated/DTO",

			"Element/Sky/Source/Generated/DTO/Certificate.json",
		]
	);

	assert!(
		Summary.Generators.iter().all(|Each| Each.ID != "Common.DTO"),

		"the planned Common.DTO row is replaced by Maintain.Codegen.DTO"
	);

	assert_eq!(
		Summary
			.Generators
			.iter()
			.find(|Each| Each.ID == "Maintain.Codegen.Reverse")
			.expect("Maintain.Codegen.Reverse row")
			.Outputs,

		vec![
			"Element/Cocoon/Source/Protocol/Generated/ReverseRoutes.ts",

			"Element/Cocoon/Source/Protocol/Generated/ReversePolicy.ts#RouteFacts",
		]
	);
}

use std::collections::BTreeSet;

use Exchange::Generation;
