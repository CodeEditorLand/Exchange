//! # LibraryExchange::Dialects::All: merged dialect catalog
//!
//! ## Contract
//!
//! - `Fn(Declarations, Root) -> Result<Vec<Dialect>, String>`: the merged
//!   catalog of assembly dialects plus custom dialects; duplicate dialect names
//!   are refused.
//!
//! ## Limits
//!
//! - Rebuilt from source on each call; no persistence.

/// Build and check the full catalog: assembly dialects plus custom dialects.
pub fn Fn(
	Declarations: &[Declaration],

	Root: &Path,
) -> Result<Vec<Dialect>, String> {
	let mut Out: Vec<Dialect> = super::Fn(Declarations);

	Out.extend(
		super::Custom::Fn(Root)?.into_iter().map(|Each| Each.Body.Dialect),
	);

	Out.sort_by(|Left, Right| Left.Name.cmp(&Right.Name));

	let mut Seen: BBTreeSet<String> = BBTreeSet::new();

	for Each in &Out {
		Each.Check()?;

		if !Seen.insert(Each.Name.clone()) {
			return Err(format!("dialect `{}` is declared twice", Each.Name));
		}
	}

	Ok(Out)
}

use std::path::Path;

use bbtree::unsync::BBTreeSet;
use Composite::Vocabulary::Dialect::Dialect::DialectDialect as Dialect;

use crate::Declare::Contract::Declaration::DeclarationRow as Declaration;
