//! # LibraryExchange::Resolve: resolve `Requires` against `Provides`
//!
//! ## Contract
//!
//! - `Fn(<Exports>) -> Resolution`: every `Requires` key is matched against the
//!   `Provides` entries of all other exports; a match becomes a `Link`, a miss
//!   becomes an `Unresolved` pair.
//! - `MUST` not resolve an export against its own `Provides`.
//! - `Unresolved_Keys` MUST return the distinct missing keys sorted.
//!
//! ## Limits
//!
//! - The first resolution pass treats every provided key as a global
//!   capability; versioned compatibility and host-level providers are later
//!   policy.

use std::collections::{BTreeMap, BTreeSet};

use Composite::Export::Export;

/// One resolved requirement edge.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Link {
	/// The export that requires the key.
	pub Requirer:String,

	/// The required key.
	pub Key:String,

	/// The exports that provide the key.
	pub Providers:Vec<String>,
}

/// Every requirement edge and every miss.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Resolution {
	/// Requirements with at least one provider.
	pub Resolved:Vec<Link>,

	/// Requirements with no provider, as `(Requirer, Key)`.
	pub Unresolved:Vec<(String, String)>,
}

impl Resolution {
	/// The distinct unresolved keys, sorted.
	pub fn Unresolved_Keys(&self) -> Vec<String> {
		let mut Keys:BTreeSet<String> = BTreeSet::new();

		for (_, Key) in &self.Unresolved {
			Keys.insert(Key.clone());
		}

		Keys.into_iter().collect()
	}
}

/// Resolve every export's `Requires` against all `Provides`.
pub fn Fn(Exports:&[Export]) -> Resolution {
	let mut Provided:BTreeMap<String, Vec<String>> = BTreeMap::new();

	for Each in Exports {
		for Key in &Each.Provides {
			Provided.entry(Key.clone()).or_default().push(Each.ID.clone());
		}
	}

	let mut Resolved:Vec<Link> = Vec::new();

	let mut Unresolved:Vec<(String, String)> = Vec::new();

	for Each in Exports {
		for Key in &Each.Requires {
			let Providers:Vec<String> = Provided
				.get(Key)
				.into_iter()
				.flatten()
				.filter(|ID| **ID != Each.ID)
				.cloned()
				.collect();

			if Providers.is_empty() {
				Unresolved.push((Each.ID.clone(), Key.clone()));
			} else {
				Resolved.push(Link {
					Requirer:Each.ID.clone(),

					Key:Key.clone(),

					Providers,
				});
			}
		}
	}

	Resolution { Resolved, Unresolved }
}
