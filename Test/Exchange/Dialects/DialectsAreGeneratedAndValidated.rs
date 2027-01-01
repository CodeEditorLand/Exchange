//! # Exchange::Test::Exchange::Dialects::DialectsAreGeneratedAndValidated: dialects are generated and validated
//!
//! ## Contract
//!
//! - `Dialects::Fn` and `Dialects::All::Fn` MUST build the assembly and custom
//!   dialect catalog; `Dialects::Check::Fn` MUST validate every export against
//!   it.
//!
//! ## Limits
//!
//! - Reads the real Element tree; counts change when declarations change.

/// Dialects are generated from the scan and exports are validated against them.
#[test]
fn Fn() {

	let Declarations = Scan::Fn(&crate::Support::Root::Fn()).expect("scan");

	assert_eq!(Dialects::Fn(&Declarations).len(), 12);

	let Catalog = Dialects::All::Fn(&Declarations, &crate::Support::Root::Fn())
		.expect("dialect catalog");

	assert_eq!(Catalog.len(), 18);

	assert!(
		Catalog
			.iter()
			.any(|Each| Each.Name == "rest.schema" && Each.Has("schema"))
	);

	assert!(
		Catalog
			.iter()
			.any(|Each| Each.Name == "common.contract" && Each.Has("dto"))
	);

	for Name in ["cocoon.ext-host", "sky.workbench", "wind.ui", "worker.task"] {
		assert!(
			Catalog.iter().any(|Each| Each.Name == Name),

			"custom dialect `{Name}` is catalogued"
		);
	}

	let Rest = Catalog
		.iter()
		.find(|Each| Each.Name == "rest.assembly")
		.expect("Rest dialect");

	assert_eq!(Rest.Version, "0.1");

	assert!(Rest.Has(Operation::Enum::Capability.As_Str()));

	assert!(Rest.Has(Operation::Enum::Material.As_Str()));

	let Exports = Project::Fn(&Declarations, &crate::Support::Root::Fn())
		.expect("project");

	Dialects::Check::Fn(&Exports, &Catalog).expect("exports conform");

	let mut Unknown_Dialect = Exports[0].clone();

	Unknown_Dialect.Dialect = String::from("unknown.assembly");

	assert!(Dialects::Check::Fn(&[Unknown_Dialect], &Catalog).is_err());

	let mut Unknown_Operation = Exports[0].clone();

	Unknown_Operation.Operation = String::from("widget");

	assert!(Dialects::Check::Fn(&[Unknown_Operation], &Catalog).is_err());
}

use Exchange::{Dialects, Project, Scan};

use Composite::Vocabulary::Dialect::Operation::DialectOperation as Operation;
