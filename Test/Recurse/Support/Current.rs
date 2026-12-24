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

	let Dialects = Dialects::All::Fn(&Declarations, &Root).expect("dialects");

	let Exports = Project::Fn(&Declarations, &Root).expect("exports");

	(Dialects, Exports)
}

use Composite::{
	Vocabulary::Dialect::Dialect::Struct as Dialect,
	Vocabulary::Export::Export::Struct as Export,
};

use Exchange::{Dialects, Project, Scan};
