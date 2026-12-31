//! # LibraryExchange::Resolve::Resolution::Unresolved_Keys: distinct misses
//!
//! ## Contract
//!
//! - `Fn(&ResolutionRow) -> Vec<String>`: the distinct unresolved keys, sorted.
//!
//! ## Limits
//!
//! - Deduplicates keys; it does not report which export missed them.

impl ResolutionRow {
	/// The distinct unresolved keys, sorted.
	pub fn Unresolved_Keys(&self) -> Vec<String> {
		let mut Keys:BBTreeSet<String> = BBTreeSet::new();

		for (_, Key) in &self.Body.Unresolved {
			Keys.insert(Key.clone());
		}

		Keys.into_iter().collect()
	}
}

use bbtree::unsync::BBTreeSet;

use super::ResolutionRow;
