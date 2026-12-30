//! # Exchange::Test::Exchange::Dialects::EveryElementHasADialect: every Element declares a dialect
//!
//! ## Contract
//!
//! - Every workspace Element directory reported by
//!   `Hosted::Workspace::Element_Directories` MUST declare at least one dialect
//!   whose name starts with `<element-lowercase>.`.
//!
//! ## Limits
//!
//! - Reads the real Element tree and the root workspace exclude list through
//!   `Hosted::Workspace`; counts change when workspace Elements are added.

/// Every workspace Element directory declares a dialect.
#[test]
fn Fn() {

	let Root = crate::Support::Root::Fn();

	let Declarations = Scan::Fn(&Root).expect("scan");

	let Catalog =
		Dialects::All::Fn(&Declarations, &Root).expect("dialect catalog");

	let mut Elements = 0;

	for Entry in Hosted::Workspace::Element_Directories(&Root) {
		let File_Name = Entry.file_name();

		let Some(Name) = File_Name.to_str() else {
			continue;
		};

		Elements += 1;

		let Prefix = format!("{}.", Name.to_lowercase());

		assert!(
			Catalog.iter().any(|Each| Each.Name.starts_with(&Prefix)),

			"Element `{}` declares a dialect",

			Name
		);
	}

	assert_eq!(Elements, 16);
}

use Exchange::{Dialects, Scan};
