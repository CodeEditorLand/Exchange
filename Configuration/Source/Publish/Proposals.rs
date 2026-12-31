//! # LibraryExchange::Publish::Proposals: publish proposals
//!
//! ## Contract
//!
//! - `Fn(Store, Proposals) -> Result<usize, String>`: writes every proposal as
//!   a `Store::Interface::Proposal` row.
//!
//! ## Limits
//!
//! - One write; a refused row fails the whole write.

/// Publish proposals into one Knowledge store.
pub fn Fn(Store:&Path, Proposals:&[Proposal]) -> Result<usize, String> {
	let Rows:Vec<Store::Interface::Proposal::Type> = Proposals
		.iter()
		.map(Store::Interface::Proposal::From_Proposal::Fn)
		.collect();

	Store::Interface::Proposal::Write(Store, &Rows)
}

use std::path::Path;

use Composite::Structure::Proposal::Proposal::ProposalProposal as Proposal;
