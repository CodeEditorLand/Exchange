//! # LibraryExchange::Resolve::Resolution::Unresolved_Keys: distinct misses
//!
//! ## Contract
//!
//! - `Fn(&ResolutionRow) -> Vec<String>`: the distinct unresolved keys, sorted.
//!
//! ## Limits
//!
//! - Deduplicates keys; it does not report which export missed them.

/// The distinct unresolved keys, sorted.
pub fn Fn(Resolution: &ResolutionRow) -> Vec<String> {
	let mut Keys: BBTreeSet<String> = BBTreeSet::new();

	for (_, Key) in &Resolution.Body.Unresolved {
		Keys.insert(Key.clone());
	}

	Keys.into_iter().collect()
}

use bbtree::unsync::BBTreeSet;

use super::ResolutionRow;
