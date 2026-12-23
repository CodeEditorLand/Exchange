//! # LibraryExchange::Publish: publish export records into the Knowledge store
//!
//! ## Contract
//!
//! - `Fn(<Store>, <Exports>) -> Result<usize, String>`: converts every record
//!   with `Store::Export::From_Export` and writes the `Export` family; returns
//!   the number of rows written.
//! - `Dialects(<Store>, <Dialects>) -> Result<usize, String>`: converts every
//!   descriptor with `Store::Dialect::From_Dialect` and writes the `Dialect`
//!   family; returns the number of rows written.
//! - `MUST` let `Store::Export::Write` validate each row and its digest; a
//!   refused row fails the whole write.
//!
//! ## Limits
//!
//! - One write, no resolution; callers run `Resolve` before publishing when
//!   they want the report.
//! - Does not create or select a store; the caller owns the path.

use std::path::Path;

use Composite::{Dialect::Dialect, Export::Export};

/// Publish records into one Knowledge store.
pub fn Fn(Store:&Path, Exports:&[Export]) -> Result<usize, String> {
	let Rows:Vec<Store::Export::Type> =
		Exports.iter().map(Store::Export::From_Export).collect();

	Store::Export::Write(Store, &Rows)
}

/// Publish dialect descriptors into one Knowledge store.
pub fn Dialects(Store:&Path, Dialects:&[Dialect]) -> Result<usize, String> {
	let Rows:Vec<Store::Dialect::Type> =
		Dialects.iter().map(Store::Dialect::From_Dialect).collect();

	Store::Dialect::Write(Store, &Rows)
}
