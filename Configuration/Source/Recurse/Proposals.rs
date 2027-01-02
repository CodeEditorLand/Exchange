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
pub fn Fn(Root: &Path) -> Result<Vec<Proposal::Struct>, String> {
	let Dir = Root.join("Element").join("Exchange").join("Proposal");

	let mut Out: Vec<Proposal::Struct> = Vec::new();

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

		Out.push(
			Proposal::Parse::Fn(&Hosted::File::Reads::Read::Fn(&Entry)?)
				.map_err(|Why| format!("{}: {Why}", Entry.display()))?,
		);
	}

	Out.sort_by(|Left, Right| Left.Body.ID.cmp(&Right.Body.ID));

	let mut Seen: BBTreeSet<String> = BBTreeSet::new();

	for Each in &Out {
		if !Seen.insert(Each.Body.ID.clone()) {
			return Err(format!(
				"proposal id `{}` is declared twice",
				Each.Body.ID
			));
		}
	}

	Ok(Out)
}

use std::path::Path;

use bbtree::unsync::BBTreeSet;
use Composite::Structure::Proposal::Proposal;
