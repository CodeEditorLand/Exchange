//! # Exchange::Test::Recurse::Support::Current: the current dialects and exports
//!
//! ## Contract
//!
//! - `Fn() -> (Vec<Dialect>, Vec<Export>)`: scans the real tree and returns the
//!   current dialect catalog and projected exports.
//!
//! ## Limits
//!
//! - Reads the real tree on every call; no caching.

/// The current dialects and exports.
pub(crate) fn Fn() -> (Vec<Dialect>, Vec<Export>) {

	let Root = crate::Support::Root::Fn();

	let Declarations = Scan::Fn(&Root).expect("scan");

	(
		Dialects::All::Fn(&Declarations, &Root).expect("dialects"),

		Project::Fn(&Declarations, &Root).expect("exports"),
	)
}

use Composite::Vocabulary::{
	Dialect::Dialect::DialectDialect as Dialect,
	Export::Export::ExportExport as Export,
};

use Exchange::{Dialects, Project, Scan};
