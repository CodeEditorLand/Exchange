//! # LibraryExchange::Resolve: resolve `Requires` against `Provides`
//!
//! ## Contract
//!
//! - `Fn(<Exports>) -> Resolution::ResolutionRow`: every `Requires` key is
//!   matched against the `Provides` entries of all other exports; a match
//!   becomes a `Link::LinkRow`, a miss becomes an `Unresolved` pair.
//! - `MUST` not resolve an export against its own `Provides`.
//! - `MUST` return every resolved link's `Providers` sorted by export id and
//!   unique, independent of the input export order.
//! - `Resolution::Unresolved_Keys::Fn` MUST return the distinct missing keys
//!   sorted.
//!
//! ## Limits
//!
//! - The first resolution pass treats every provided key as a global
//!   capability; versioned compatibility and host-level providers are later
//!   policy.

/// Resolve every export's `Requires` against all `Provides`.
pub fn Fn(Exports: &[Export]) -> Resolution::ResolutionRow {

	let mut Provided: BBTreeMap<String, Vec<String>> = BBTreeMap::new();

	for Each in Exports {
		for Key in &Each.Provides {
			Provided.entry(Key.clone()).or_default().push(Each.ID.clone());
		}
	}

	let mut Resolved: Vec<Link::LinkRow> = Vec::new();

	let mut Unresolved: Vec<(String, String)> = Vec::new();

	for Each in Exports {
		for Key in &Each.Requires {
			let mut Providers: Vec<String> = Provided
				.get(Key)
				.into_iter()
				.flatten()
				.filter(|ID| **ID != Each.ID)
				.cloned()
				.collect();

			if Providers.is_empty() {
				Unresolved.push((Each.ID.clone(), Key.clone()));
			} else {
				Providers.sort();

				Providers.dedup();

				Resolved.push(Link::LinkRow::From_Body(
					format!("{}->{}", Each.ID, Key),

					Link::ResolveLinkRow {
						Requirer: Each.ID.clone(),

						Key: Key.clone(),

						Providers,
					},
				));
			}
		}
	}

	Resolution::ResolutionRow::From_Body(
		String::from("Exchange.Resolution"),

		Resolution::ResolveResolution { Resolved, Unresolved },
	)
}

pub mod Link;

pub mod Resolution;

use bbtree::unsync::BBTreeMap;

use Composite::Vocabulary::Export::Export::ExportExport as Export;
