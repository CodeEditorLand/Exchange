//! # LibraryExchange::Publish: publish export records into the Knowledge store
//!
//! ## Contract
//!
//! - `Fn(<Store>, <Exports>) -> Result<usize, String>`: converts every record
//!   with `Store::Interface::Exchange::Export::From_Export::Fn` and writes the `Export`
//!   family; returns the number of rows written.
//! - `Dialects::Fn(<Store>, <Dialects>) -> Result<usize, String>`: converts
//!   every descriptor with `Store::Interface::Exchange::Dialect::From_Dialect::Fn` and
//!   writes the `Dialect` family; returns the number of rows written.
//! - `Proposals::Fn(<Store>, <Proposals>) -> Result<usize, String>`: writes
//!   every proposal as a `Store::Interface::Exchange::Proposal` row.
//! - `Readings::Fn(<Store>, <Readings>) -> Result<usize, String>`: writes every
//!   Recurse reading as a `Store::Interface::Exchange::Reading` row.
//! - `MUST` let `Store::Interface::Exchange::Export::Write` validate each row and its
//!   digest; a refused row fails the whole write.
//!
//! ## Limits
//!
//! - One write, no resolution; callers run `Resolve` before publishing when
//!   they want the report.
//! - Does not create or select a store; the caller owns the path.

/// Publish records into one Knowledge store.
pub fn Fn(Store: &Path, Exports: &[Export]) -> Result<usize, String> {
	let Rows: Vec<Store::Interface::Exchange::Export::Type> =
		Exports.iter().map(Store::Interface::Exchange::Export::From_Export::Fn).collect();

	Store::Interface::Exchange::Export::Write(Store, &Rows)
}

pub mod Dialects;

pub mod Proposals;

pub mod Readings;

use std::path::Path;

use Composite::Vocabulary::Export::Export::ExportExport as Export;
