//! # LibraryExchange::Dialects: the Element dialect catalog
//!
//! ## Contract
//!
//! - `Fn(<Declarations>) -> Vec<Dialect>`: one dialect per Element, version
//!   `0.1` (`Version::Const`), operations from the closed
//!   `Composite::Vocabulary::Dialect::Operation::DialectOperation` vocabulary
//!   (`capability`, `material`), sorted by name and unique.
//! - `Name::Fn(<Element>) -> String`: `<element-lowercase>.assembly`, the
//!   dialect an Element's `Element_Assembly!` declaration owns.
//! - `Custom::Fn(<Root>) -> Result<Vec<CustomDialectRow>, String>`: one
//!   dialect per Element `Export.rs`/`Export.ts` declaration (including a
//!   `Runtime/` category path) `DIALECT` constant, carrying the optional
//!   `EXPORTS` payloads whose operations belong to that dialect.
//! - `All::Fn(<Declarations>, <Root>) -> Result<Vec<Dialect>, String>`: the
//!   merged catalog; duplicate dialect names are refused.
//! - `Check::Fn(<Exports>, <Dialects>) -> Result<(), String>`: every export
//!   names a known dialect and an operation that dialect declares; every
//!   dialect descriptor passes
//!   `Composite::Vocabulary::Dialect::Dialect::DialectDialect::Check`.
//!
//! ## Limits
//!
//! - Assembly dialects are derived; custom dialects are declared by a single
//!   `DIALECT` constant per `Export.rs`/`Export.ts` plus an optional `EXPORTS`
//!   payload constant.
//! - No persistence yet; the catalog is rebuilt from source on each scan.

/// Build one dialect per Element assembly.
pub fn Fn(Declarations: &[Declaration]) -> Vec<Dialect> {

	let Operations:Vec<&str> =
		Operation::ALL.iter().copied().map(|Each| Each.As_Str()).collect();

	let mut Out: Vec<Dialect> = Declarations
		.iter()
		.map(|Each| {
			Dialect::New(
				&Name::Fn(&Each.Body.Element),

				Version::Const,

				&Operations,
			)
		})
		.collect();

	Out.sort_by(|Left, Right| Left.Name.cmp(&Right.Name));

	Out.dedup_by(|Left, Right| Left.Name == Right.Name);

	Out
}

pub mod All;

pub mod Check;

pub mod Custom;

pub mod CustomDialect;

pub mod Name;

pub mod Version;

use Composite::Vocabulary::Dialect::{
	Dialect::DialectDialect as Dialect,
	Operation::DialectOperation as Operation,
};

use crate::Declare::Contract::Declaration::DeclarationRow as Declaration;
