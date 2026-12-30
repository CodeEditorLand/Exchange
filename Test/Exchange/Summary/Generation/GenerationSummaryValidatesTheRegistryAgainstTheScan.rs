//! # Exchange::Test::Exchange::Summary::Generation::GenerationSummaryValidatesTheRegistryAgainstTheScan: the registry is validated against the scan
//!
//! ## Contract
//!
//! - `Generation::Fn` MUST derive the generation catalog from the published
//!   `DerivedGenerationRegistry` rows in `Target/Knowledge.redb`, validate them
//!   against the Exchange assembly and custom-dialect scan and report the
//!   owner, generator, output, status and dialect rows.
//!
//! ## Limits
//!
//! - Reads the real Element tree and the published store rows (after `Maintain
//!   Build`); a new Element assembly adds rows rather than breaking a count
//!   pin, and duplicate outputs are allowed only when the registry `Overlaps`
//!   rows allowlist them.

/// The generation summary validates the registry against the scan and carries
/// the rows.
#[test]
fn Fn() {
	let Summary = Generation::Fn(&crate::Support::Root::Fn())
		.expect("generation catalog");

	let mut IDs:BBTreeSet<String> = BBTreeSet::new();

	let mut Outputs:BBTreeSet<String> = BBTreeSet::new();

	for Row in &Summary.Generators {
		assert!(IDs.insert(Row.ID.clone()), "duplicate id `{}`", Row.ID);

		for Output in &Row.Outputs {
			if !Outputs.insert(Output.clone()) {
				assert!(
					Summary.Overlaps.contains(Output),
					"duplicate output `{Output}` is not in the registry \
					 Overlaps allowlist"
				);
			}
		}
	}

	let Common = Summary
		.Owners
		.iter()
		.find(|Each| Each.Name == "Common")
		.expect("Common owner");

	assert_eq!(Common.Root, "Element/Common");

	assert_eq!(Common.Provides, vec!["DTO"]);

	assert_eq!(Common.Dialects, vec!["common.assembly", "common.contract"]);

	let Exchange = Summary
		.Owners
		.iter()
		.find(|Each| Each.Name == "Exchange")
		.expect("Exchange owner");

	assert_eq!(Exchange.Dialects, vec!["exchange.assembly"]);

	let Maintain = Summary
		.Owners
		.iter()
		.find(|Each| Each.Name == "Maintain")
		.expect("Maintain owner");

	assert_eq!(Maintain.Dialects, vec!["maintain.assembly"]);

	assert!(
		Summary.Owners.iter().all(|Each| Each.Name != "Water"),
		"Water is not a generation owner after its retirement"
	);

	assert!(
		Summary.Generators.iter().all(|Each| {
			Each.ID != "Exchange.Catalog" && Each.ID != "Exchange.Generation"
		}),
		"the typed Exchange summaries emit no artifact and have no generator row"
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
		"Element/Maintain/CodegenDTO/Source/Generator/DTO/Fn.rs"
	);

	assert_eq!(DTO.Status, "Migrated");

	assert!(
		Summary.Generators.iter().all(|Each| Each.ID != "Common.DTO"),
		"the planned Common.DTO row is replaced by Maintain.Codegen.DTO"
	);
}


use Exchange::Generation;

use bbtree::unsync::BBTreeSet;
