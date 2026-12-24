//! # Exchange::Test::GeneratedChecks::GeneratedConformanceChecksCoverEveryExport: one check per export
//!
//! ## Contract
//!
//! - `Checks::Conformance::Export_Conformance::Fn` MUST produce one check per
//!   projected export and every check MUST name a declared dialect and
//!   operation.
//! - `Checks::Conformance::Coverage::Fn` MUST pass for the real tree; every
//!   dialect and export is covered without hand-written per-item assertions.
//!
//! ## Limits
//!
//! - Reads the real Element tree; counts change when declarations change.
//! - Expected compatibility values are the documented version rule.

/// Generated conformance checks cover every export and the coverage gate passes.
#[test]
fn Fn() {
	let Declarations = Scan::Fn(&crate::Support::Root::Fn()).expect("scan");

	let Catalog =
		Dialects::All::Fn(&Declarations, &crate::Support::Root::Fn())
			.expect("catalog");

	let Exports =
		Project::Fn(&Declarations, &crate::Support::Root::Fn())
			.expect("project");

	let Checks = Checks::Conformance::Export_Conformance::Fn(&Exports);

	assert_eq!(Checks.len(), Exports.len());

	let mut Seen:BTreeSet<String> = BTreeSet::new();

	for Check in &Checks {
		assert!(
			Seen.insert(Check.ID.clone()),
			"duplicate check `{}`",
			Check.ID
		);

		let Found = Catalog
			.iter()
			.find(|Each| Each.Name == Check.Dialect)
			.unwrap_or_else(|| {
				panic!(
					"export `{}` names unknown dialect `{}`",
					Check.ID, Check.Dialect
				)
			});

		assert!(
			Found.Has(&Check.Operation),
			"export `{}` operation `{}` is declared",
			Check.ID,
			Check.Operation
		);
	}

	assert_eq!(Seen.len(), Exports.len());

	Checks::Conformance::Coverage::Fn(&Catalog, &Exports)
		.expect("generated checks cover the tree");
}

use std::collections::BTreeSet;

use Exchange::{Checks, Dialects, Project, Scan};
