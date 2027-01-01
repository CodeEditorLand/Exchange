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

/// Generated conformance checks cover every export and the coverage gate
/// passes.
#[test]
fn Fn() {

	let Declarations = Scan::Fn(&crate::Support::Root::Fn()).expect("scan");

	let Catalog = Dialects::All::Fn(&Declarations, &crate::Support::Root::Fn())
		.expect("catalog");

	let Exports = Project::Fn(&Declarations, &crate::Support::Root::Fn())
		.expect("project");

	let Checks = Checks::Conformance::Export_Conformance::Fn(&Exports);

	assert_eq!(Checks.len(), Exports.len());

	let mut Seen: BBTreeSet<String> = BBTreeSet::new();

	for Check in &Checks {
		assert!(
			Seen.insert(Check.Body.ID.clone()),

			"duplicate check `{}`",

			Check.Body.ID
		);

		assert!(Check.Validate().is_ok());

		assert!(
			Catalog
				.iter()
				.find(|Each| Each.Name == Check.Body.Dialect)
				.unwrap_or_else(|| {
					panic!(
						"export `{}` names unknown dialect `{}`",

						Check.Body.ID, Check.Body.Dialect
					)
				})
				.Has(&Check.Body.Operation),

			"export `{}` operation `{}` is declared",

			Check.Body.ID,

			Check.Body.Operation
		);
	}

	assert_eq!(Seen.len(), Exports.len());

	Checks::Conformance::Coverage::Fn(&Catalog, &Exports)
		.expect("generated checks cover the tree");
}

use Exchange::{Checks, Dialects, Project, Scan};

use bbtree::unsync::BBTreeSet;
