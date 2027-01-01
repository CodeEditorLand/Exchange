//! # Exchange::Test::Exchange::Declare::DeclareReadsAirAssembly: Air's assembly is read
//!
//! ## Contract
//!
//! - `Declare::Fn` MUST read one `Element_Assembly!` declaration from source.
//!
//! ## Limits
//!
//! - Reads the real `Element/Air/Configuration/Source/Assembly.rs` file.

/// `Declare::Fn` reads Air's Element assembly declaration.
#[test]
fn Fn() {
	let Path = crate::Support::Root::Fn()
		.join("Element")
		.join("Air")
		.join("Configuration")
		.join("Source")
		.join("Assembly.rs");

	let Declaration = Declare::Fn(&Path).expect("Air declaration");

	assert!(Declaration.Validate().is_ok());

	assert_eq!(Declaration.NoticeID, "Air");

	assert_eq!(Declaration.Body.Element, "Air");

	assert_eq!(Declaration.Body.Materials.len(), 8);

	assert!(
		Declaration.Body.Materials.iter().all(|Each| Each.Validate().is_ok())
	);

	assert_eq!(Declaration.Body.Requires, vec!["clock", "socket"]);

	assert_eq!(Declaration.Body.Provides, vec!["daemon"]);
}

use Exchange::Declare;
