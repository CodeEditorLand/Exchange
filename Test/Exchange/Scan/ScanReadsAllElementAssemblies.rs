//! # Exchange::Test::Exchange::Scan::ScanReadsAllElementAssemblies: every Element assembly is scanned
//!
//! ## Contract
//!
//! - `Scan::Fn` MUST return every Element assembly under the Land root.
//!
//! ## Limits
//!
//! - Reads the real Element tree; counts change when assemblies are added.

/// `Scan::Fn` returns every Element assembly under the Land root.
#[test]
fn Fn() {

	let Declarations = Scan::Fn(&crate::Support::Root::Fn()).expect("scan");

	assert_eq!(Declarations.len(), 12);

	for Name in ["Air", "Cache", "Exchange", "Mist", "Rest", "Vine"] {
		assert!(
			Declarations.iter().any(|Each| Each.Body.Element == Name),

			"Element `{Name}` is scanned"
		);
	}
}

use Exchange::Scan;
