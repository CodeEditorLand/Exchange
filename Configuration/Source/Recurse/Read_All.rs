//! # LibraryExchange::Recurse::Read_All: read every proposal's reading
//!
//! ## Contract
//!
//! - `Fn(Root) -> Result<Vec<Reading::ReadingRow>, String>`: read every
//!   proposal directory entry and return its reading.
//!
//! ## Limits
//!
//! - Calls `Proposals::Fn` then `Recurse::Fn` per proposal.

/// Read every proposal directory entry and return its reading.
pub fn Fn(Root: &Path) -> Result<Vec<Reading>, String> {
	let mut Out: Vec<Reading> = Vec::new();

	for Each in super::Proposals::Fn(Root)? {
		Out.push(super::Fn(&Each, Root)?);
	}

	Ok(Out)
}

use std::path::Path;

use super::Reading::ReadingRow as Reading;
