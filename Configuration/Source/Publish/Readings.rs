//! # LibraryExchange::Publish::Readings: publish Recurse readings
//!
//! ## Contract
//!
//! - `Fn(Store, Readings) -> Result<usize, String>`: writes every Recurse
//!   reading as a `Store::Interface::Exchange::Reading` row.
//!
//! ## Limits
//!
//! - One write; a refused row fails the whole write.

/// Publish Recurse readings into one Knowledge store.
pub fn Fn(Store: &Path, Readings: &[Reading]) -> Result<usize, String> {
	let Rows: Vec<Store::Interface::Exchange::Reading::Type> = Readings
		.iter()
		.map(|Each| {
			Store::Interface::Exchange::Reading::New::Fn(
				&Each.Body.Proposal,
				&Each.Body.Placement,
				&crate::Recurse::Reading::Text::Fn(Each),
			)
		})
		.collect();

	Store::Interface::Exchange::Reading::Write(Store, &Rows)
}

use std::path::Path;

use crate::Recurse::Reading::ReadingRow as Reading;
