//! # CLI::Run::Artifact::Recurse: reverse-project one proposal
//!
//! ## Contract
//!
//! - `Fn(<Proposal_Path>, <Root>) -> Result<()>`: reverse-project one proposal
//!   file and print its placement reading; with no proposal file, read every
//!   proposal under the root.
//!
//! ## Limits
//!
//! - Prints human-readable lines only.

/// Reverse-project one proposal file and print its placement reading.
pub(in crate::CLI::Run) fn Fn(
	Proposal_Path:Option<&Path>,

	Root:&Path,
) -> Result<()> {
	if let Some(Proposal_Path) = Proposal_Path {
		let Text = Hosted::File::Read::Fn(Proposal_Path)
			.map_err(anyhow::Error::msg)?;

		let Reading = crate::Recurse::Fn(
			&Composite::Structure::Proposal::Proposal::ProposalProposal::Parse(
				&Text,
			)
			.map_err(anyhow::Error::msg)?,
			Root,
		)
		.map_err(anyhow::Error::msg)?;

		println!("{}", crate::Recurse::Reading::Text::Fn(&Reading));

		return Ok(());
	}

	let Readings =
		crate::Recurse::Read_All::Fn(Root).map_err(anyhow::Error::msg)?;

	if Readings.is_empty() {
		println!("0 proposals");

		return Ok(());
	}

	for (Index, Reading) in Readings.iter().enumerate() {
		if Index > 0 {
			println!();
		}

		println!("{}", crate::Recurse::Reading::Text::Fn(Reading));
	}

	Ok(())
}

use std::path::Path;

use anyhow::Result;
