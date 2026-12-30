//! # Exchange::Test::Exchange::Publish::PublishWritesAndReadsExports: records publish and read back
//!
//! ## Contract
//!
//! - `Publish::Fn` MUST write the records to a scratch store and read them
//!   back; `Publish::Dialects::Fn` MUST write the dialect descriptors.
//!
//! ## Limits
//!
//! - Uses a scratch store under the system temp directory.

/// Exports and dialects publish to the store and read back with the same count.
#[test]
fn Fn() {

	let At = std::env::temp_dir()
		.join(format!("land-exchange-{}.redb", std::process::id()));

	let _ = std::fs::remove_file(&At);

	let Declarations = Scan::Fn(&crate::Support::Root::Fn()).expect("scan");

	let Exports = Project::Fn(&Declarations, &crate::Support::Root::Fn())
		.expect("project");

	let Dialects =
		Dialects::All::Fn(&Declarations, &crate::Support::Root::Fn())
			.expect("dialect catalog");

	assert_eq!(
		Publish::Dialects::Fn(&At, &Dialects).expect("publish dialects"),

		Dialects.len()
	);

	assert_eq!(
		Store::Interface::Dialect::Read(&At).expect("read dialects").len(),

		Dialects.len()
	);

	assert_eq!(Publish::Fn(&At, &Exports).expect("publish"), Exports.len());

	assert_eq!(
		Store::Interface::Export::Read(&At).expect("read").len(),

		Exports.len()
	);

	let _ = std::fs::remove_file(&At);
}

use Exchange::{Dialects, Project, Publish, Scan};
