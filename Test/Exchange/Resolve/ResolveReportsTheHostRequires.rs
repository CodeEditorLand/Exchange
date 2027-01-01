//! # Exchange::Test::Exchange::Resolve::ResolveReportsTheHostRequires: the host requires are reported
//!
//! ## Contract
//!
//! - `Resolve::Fn` MUST report `clock`, `filesystem` and `socket` as the only
//!   unresolved keys.
//!
//! ## Limits
//!
//! - Reads the real Element tree; counts change when declarations change.

/// `Resolve::Fn` reports the host requires as the unresolved keys.
#[test]
fn Fn() {

	let Declarations = Scan::Fn(&crate::Support::Root::Fn()).expect("scan");

	let Exports = Project::Fn(&Declarations, &crate::Support::Root::Fn())
		.expect("project");

	let Resolution = Resolve::Fn(&Exports);

	assert_eq!(
		Resolve::Resolution::Unresolved_Keys::Fn(&Resolution),

		vec!["clock", "filesystem", "socket"]
	);

	assert!(Resolution.Validate().is_ok());

	assert_eq!(Resolution.NoticeID, "Exchange.Resolution");

	assert_eq!(Resolution.Body.Unresolved.len(), 32);

	assert!(Resolution.Body.Resolved.is_empty());
}

use Exchange::{Project, Resolve, Scan};
