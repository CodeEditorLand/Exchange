//! # Exchange::Test::Exchange::Dialects::EveryElementHasADialect: every Element declares a dialect
//!
//! ## Contract
//!
//! - Every Element directory under `Element` MUST declare at least one dialect
//!   whose name starts with `<element-lowercase>.`.
//!
//! ## Limits
//!
//! - Reads the real Element tree; counts change when Elements are added.

/// Every Element directory declares a dialect.
#[test]
fn Fn() {

	let Root = crate::Support::Root::Fn();

	let Declarations = Scan::Fn(&Root).expect("scan");

	let Catalog =
		Dialects::All::Fn(&Declarations, &Root).expect("dialect catalog");

	let mut Elements = 0;

	for Entry in std::fs::read_dir(Root.join("Element")).expect("Element dir") {
		let Entry = Entry.expect("entry");

		let Name = Entry.file_name().to_string_lossy().to_string();

		if !Entry.path().is_dir() || Name.starts_with('.') {
			continue;
		}

		Elements += 1;

		let Prefix = format!("{}.", Name.to_lowercase());

		assert!(
			Catalog.iter().any(|Each| Each.Name.starts_with(&Prefix)),

			"Element `{}` declares a dialect",

			Name
		);
	}

	assert_eq!(Elements, 17);
}

use Exchange::{Dialects, Scan};
