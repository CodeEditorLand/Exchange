//! # LibraryExchange::Generation::Support::Scanned_Dialects: scanned dialects
//!
//! ## Contract
//!
//! - `Fn(<Root>) -> Result<BTreeMap<String, Vec<String>>, String>`: the
//!   dialects Exchange scans for each Element, keyed by Element name.
//!
//! ## Limits
//!
//! - Sorted and deduplicated per Element; rebuilt from source on each call.

use std::collections::BTreeMap;
use std::path::Path;

/// The dialects Exchange scans for each Element, keyed by Element name.
pub(in crate::Generation) fn Fn(
	Root:&Path,
) -> Result<BTreeMap<String, Vec<String>>, String> {
	let Declarations = crate::Scan::Fn(Root)?;

	let Custom = crate::Dialects::Custom::Fn(Root)?;

	let mut Out:BTreeMap<String, Vec<String>> = BTreeMap::new();

	for Each in &Declarations {
		Out.entry(Each.Element.clone())
			.or_default()
			.push(crate::Dialects::Name::Fn(&Each.Element));
	}

	for Each in &Custom {
		Out.entry(Each.Owner.clone())
			.or_default()
			.push(Each.Dialect.Name.clone());
	}

	for Dialects in Out.values_mut() {
		Dialects.sort();

		Dialects.dedup();
	}

	Ok(Out)
}
