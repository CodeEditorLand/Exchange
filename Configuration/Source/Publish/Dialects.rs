//! # LibraryExchange::Publish::Dialects: publish dialect descriptors
//!
//! ## Contract
//!
//! - `Fn(Store, Dialects) -> Result<usize, String>`: converts every descriptor
//!   with `Store::Interface::Dialect::From_Dialect::Fn` and writes the
//!   `Dialect` family; returns the number of rows written.
//!
//! ## Limits
//!
//! - One write; a refused row fails the whole write.

/// Publish dialect descriptors into one Knowledge store.
pub fn Fn(Store: &Path, Dialects: &[Dialect]) -> Result<usize, String> {
	let Rows: Vec<Store::Interface::Dialect::Type> = Dialects
		.iter()
		.map(Store::Interface::Dialect::From_Dialect::Fn)
		.collect();

	Store::Interface::Dialect::Write(Store, &Rows)
}

use std::path::Path;

use Composite::Vocabulary::Dialect::Dialect::DialectDialect as Dialect;
