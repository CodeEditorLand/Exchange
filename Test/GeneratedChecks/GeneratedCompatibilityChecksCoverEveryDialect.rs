//! # Exchange::Test::GeneratedChecks::GeneratedCompatibilityChecksCoverEveryDialect: four checks per dialect
//!
//! ## Contract
//!
//! - `Checks::Compatibility::Dialect_Compatibility::Fn` MUST produce four
//!   checks per scanned dialect (self, minor bump, patch bump, major bump), and
//!   every check's actual `Compatible_With` result MUST equal the independent
//!   expectation.
//!
//! ## Limits
//!
//! - Reads the real Element tree; counts change when declarations change.
//! - Expected compatibility values are the documented version rule.

/// Generated compatibility checks cover every dialect with four checks each.
#[test]
fn Fn() {

	let Declarations = Scan::Fn(&crate::Support::Root::Fn()).expect("scan");

	let Catalog = Dialects::All::Fn(&Declarations, &crate::Support::Root::Fn())
		.expect("catalog");

	let Checks = Checks::Compatibility::Dialect_Compatibility::Fn(&Catalog);

	assert_eq!(Checks.len(), Catalog.len() * 4);

	let mut Seen: BBTreeSet<String> = BBTreeSet::new();

	for Check in &Checks {
		assert!(Check.Validate().is_ok());

		Seen.insert(Check.Body.Dialect.clone());

		assert_eq!(
			Check.Body.Consumer.Compatible_With(&Check.Body.Provider),

			Check.Body.Expected,

			"{}: {} vs {}",

			Check.Body.Dialect,

			Check.Body.Consumer.Text(),

			Check.Body.Provider.Text()
		);
	}

	assert_eq!(Seen.len(), Catalog.len());

	for Each in &Catalog {
		assert_eq!(
			Checks
				.iter()
				.filter(|Check| Check.Body.Dialect == Each.Name)
				.count(),

			4,

			"dialect `{}` has four generated checks",

			Each.Name
		);
	}
}

use Exchange::{Checks, Dialects, Scan};

use bbtree::unsync::BBTreeSet;
