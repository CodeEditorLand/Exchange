//! # LibraryExchange::Generation::Support::Scanned_Dialects: scanned dialects
//!
//! ## Contract
//!
//! - `Fn(<Root>) -> Result<BBTreeMap<String, Vec<String>>, String>`: the
//!   dialects Exchange scans for each Element, keyed by Element name.
//!
//! ## Limits
//!
//! - Sorted and deduplicated per Element; rebuilt from source on each call.

/// The dialects Exchange scans for each Element, keyed by Element name.
pub(in crate::Generation) fn Fn(
	Root: &Path,
) -> Result<BBTreeMap<String, Vec<String>>, String> {
	let Declarations = crate::Scan::Fn(Root)?;

	let Custom = crate::Dialects::Custom::Fn(Root)?;

	let mut Out: BBTreeMap<String, Vec<String>> = BBTreeMap::new();

	for Each in &Declarations {
		Out.entry(Each.Body.Element.clone())
			.or_default()
			.push(crate::Dialects::Name::Fn(&Each.Body.Element));
	}

	for Each in &Custom {
		Out.entry(Each.Body.Owner.clone())
			.or_default()
			.push(Each.Body.Dialect.Name.clone());
	}

	for Dialects in Out.values_mut() {
		Dialects.sort();

		Dialects.dedup();
	}

	Ok(Out)
}

use std::path::Path;

use bbtree::unsync::BBTreeMap;
