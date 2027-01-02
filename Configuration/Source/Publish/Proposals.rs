//! # LibraryExchange::Publish::Proposals: publish proposals
//!
//! ## Contract
//!
//! - `Fn(Store, Proposals) -> Result<usize, String>`: writes every proposal as
//!   a `Store::Interface::Exchange::Proposal` row.
//!
//! ## Limits
//!
//! - One write; a refused row fails the whole write.

/// Publish proposals into one Knowledge store.
pub fn Fn(
	Store: &Path,

	Proposals: &[Proposal::Struct],
) -> Result<usize, String> {
	let Rows: Vec<Store::Interface::Exchange::Proposal::Type> = Proposals
		.iter()
		.map(Store::Interface::Exchange::Proposal::From_Proposal::Fn)
		.collect();

	Store::Interface::Exchange::Proposal::Write(Store, &Rows)
}

use std::path::Path;

use Composite::Structure::Proposal::Proposal;
