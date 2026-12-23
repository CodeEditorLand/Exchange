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
//! - `Proposals(<Store>, <Proposals>) -> Result<usize, String>`: writes every
//!   proposal as a `Store::Proposal` row.
//! - `Readings(<Store>, <Readings>) -> Result<usize, String>`: writes every
//!   Recurse reading as a `Store::Reading` row.
//! - `MUST` let `Store::Export::Write` validate each row and its digest; a
//!   refused row fails the whole write.
//!
//! ## Limits
//!
//! - One write, no resolution; callers run `Resolve` before publishing when
//!   they want the report.
//! - Does not create or select a store; the caller owns the path.

use std::path::Path;

use Composite::{Dialect::Dialect, Export::Export, Proposal::Proposal};

use crate::Recurse::Reading;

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

/// Publish proposals into one Knowledge store.
pub fn Proposals(Store:&Path, Proposals:&[Proposal]) -> Result<usize, String> {
	let Rows:Vec<Store::Proposal::Type> =
		Proposals.iter().map(Store::Proposal::From_Proposal).collect();

	Store::Proposal::Write(Store, &Rows)
}

/// Publish Recurse readings into one Knowledge store.
pub fn Readings(Store:&Path, Readings:&[Reading]) -> Result<usize, String> {
	let Rows:Vec<Store::Reading::Type> = Readings
		.iter()
		.map(|Each| {
			Store::Reading::New(&Each.Proposal, &Each.Placement, &Each.Text())
		})
		.collect();

	Store::Reading::Write(Store, &Rows)
}
