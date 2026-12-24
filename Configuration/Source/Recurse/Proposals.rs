//! # LibraryExchange::Recurse::Proposals: read proposal files
//!
//! ## Contract
//!
//! - `Fn(Root) -> Result<Vec<Proposal>, String>`: read every
//!   `Element/Exchange/Proposal/*.proposal` file, sorted by id, refusing a
//!   duplicate id.
//!
//! ## Limits
//!
//! - Returns an empty list when the proposal directory is absent.

/// Read every `Element/Exchange/Proposal/*.proposal` file.
pub fn Fn(Root:&Path) -> Result<Vec<Proposal>, String> {
	let Dir = Root.join("Element").join("Exchange").join("Proposal");

	let mut Out:Vec<Proposal> = Vec::new();

	if !Dir.is_dir() {
		return Ok(Out);
	}

	for Entry in Hosted::Walk::Entries::Fn(&Dir) {
		if !Entry.is_file() {
			continue;
		}

		if Entry.extension().and_then(|Each| Each.to_str()) != Some("proposal")
		{
			continue;
		}

		let Text = Hosted::File::Read::Fn(&Entry)?;

		let Each = Proposal::Parse(&Text)
			.map_err(|Why| format!("{}: {Why}", Entry.display()))?;

		Out.push(Each);
	}

	Out.sort_by(|Left, Right| Left.ID.cmp(&Right.ID));

	let mut Seen:BTreeSet<String> = BTreeSet::new();

	for Each in &Out {
		if !Seen.insert(Each.ID.clone()) {
			return Err(format!("proposal id `{}` is declared twice", Each.ID));
		}
	}

	Ok(Out)
}

use std::collections::BTreeSet;
use std::path::Path;

use Composite::Structure::Proposal::Proposal::Struct as Proposal;
