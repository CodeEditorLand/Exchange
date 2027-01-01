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

	assert!(Summary.Validate().is_ok());

	assert_eq!(Summary.NoticeID, "Exchange.Generation");

	let mut IDs: BBTreeSet<String> = BBTreeSet::new();

	let mut Outputs: BBTreeSet<String> = BBTreeSet::new();

	for Row in &Summary.Body.Generators {
		assert!(Row.Validate().is_ok());

		assert!(
			IDs.insert(Row.Body.ID.clone()),
			"duplicate id `{}`",
			Row.Body.ID
		);

		for Output in &Row.Body.Outputs {
			if !Outputs.insert(Output.clone()) {
				assert!(
					Summary.Body.Overlaps.contains(Output),
					"duplicate output `{Output}` is not in the registry \
					 Overlaps allowlist"
				);
			}
		}
	}

	let Common = Summary
		.Body
		.Owners
		.iter()
		.find(|Each| Each.Body.Name == "Common")
		.expect("Common owner");

	assert!(Common.Validate().is_ok());

	assert_eq!(Common.Body.Root, "Element/Common");

	assert_eq!(Common.Body.Provides, vec!["DTO"]);

	assert_eq!(
		Common.Body.Dialects,
		vec!["common.assembly", "common.contract"]
	);

	let Exchange = Summary
		.Body
		.Owners
		.iter()
		.find(|Each| Each.Body.Name == "Exchange")
		.expect("Exchange owner");

	assert_eq!(Exchange.Body.Dialects, vec!["exchange.assembly"]);

	let Maintain = Summary
		.Body
		.Owners
		.iter()
		.find(|Each| Each.Body.Name == "Maintain")
		.expect("Maintain owner");

	assert_eq!(Maintain.Body.Dialects, vec!["maintain.assembly"]);

	assert!(
		Summary.Body.Owners.iter().all(|Each| Each.Body.Name != "Water"),
		"Water is not a generation owner after its retirement"
	);

	assert!(
		Summary.Body.Generators.iter().all(|Each| {
			Each.Body.ID != "Exchange.Catalog"
				&& Each.Body.ID != "Exchange.Generation"
		}),
		"the typed Exchange summaries emit no artifact and have no generator row"
	);

	let DTO = Summary
		.Body
		.Generators
		.iter()
		.find(|Each| Each.Body.ID == "Maintain.Codegen.DTO")
		.expect("Maintain.Codegen.DTO row");

	assert_eq!(DTO.Body.Owner, "Maintain");

	assert_eq!(DTO.Body.Producer, "Maintain Codegen DTO");

	assert_eq!(
		DTO.Body.Source,
		"Element/Maintain/CodegenDTO/Source/Generator/DTO/Fn.rs"
	);

	assert_eq!(DTO.Body.Status, "Migrated");

	assert!(
		Summary.Body.Generators.iter().all(|Each| Each.Body.ID != "Common.DTO"),
		"the planned Common.DTO row is replaced by Maintain.Codegen.DTO"
	);
}

use Exchange::Generation;
use bbtree::unsync::BBTreeSet;
