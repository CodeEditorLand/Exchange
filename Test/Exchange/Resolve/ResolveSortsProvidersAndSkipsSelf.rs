//! # Exchange::Test::Exchange::Resolve::ResolveSortsProvidersAndSkipsSelf: providers are sorted and self is skipped
//!
//! ## Contract
//!
//! - `Resolve::Fn` MUST return each resolved link's `Providers` sorted by
//!   export id and unique, independent of input order.
//! - An export's own `Provides` MUST NOT satisfy its `Requires`; the miss is
//!   reported in `Unresolved`.
//!
//! ## Limits
//!
//! - Pure synthetic export records; no filesystem or store access.

/// Providers are sorted and never include the requirer itself.
#[test]
fn Fn() {

	let Exports = vec![
		Export::New(
			"Zeta/z",

			"Zeta",

			"zeta.assembly",

			"capability",

			"Composite/Assembly",

			"0.0.1",

			&[],

			&[],

			&[],

			&["key"],

			"Element/Zeta/Configuration/Source/Assembly.rs",
		),

		Export::New(
			"Beta/b",

			"Beta",

			"beta.assembly",

			"capability",

			"Composite/Assembly",

			"0.0.1",

			&[],

			&[],

			&[],

			&["key"],

			"Element/Beta/Configuration/Source/Assembly.rs",
		),

		Export::New(
			"Alpha/a",

			"Alpha",

			"alpha.assembly",

			"capability",

			"Composite/Assembly",

			"0.0.1",

			&[],

			&[],

			&["key", "own"],

			&["key", "own"],

			"Element/Alpha/Configuration/Source/Assembly.rs",
		),

		Export::New(
			"Mid/m",

			"Mid",

			"mid.assembly",

			"capability",

			"Composite/Assembly",

			"0.0.1",

			&[],

			&[],

			&["own"],

			&[],

			"Element/Mid/Configuration/Source/Assembly.rs",
		),
	];

	let Resolution = Resolve::Fn(&Exports);

	let Key = Resolution
		.Resolved
		.iter()
		.find(|Each| Each.Requirer == "Alpha/a" && Each.Key == "key")
		.expect("Alpha/a resolves key from the other Elements");

	assert_eq!(
		Key.Providers,

		vec!["Beta/b".to_string(), "Zeta/z".to_string()],

		"providers are sorted by export id and exclude Alpha/a itself"
	);

	assert!(
		!Key.Providers.iter().any(|Each| Each == "Alpha/a"),

		"an export never resolves its own Provides: {:?}",

		Key.Providers
	);

	assert!(
		Resolution.Unresolved.iter().any(|(Requirer, Missing)| {
			Requirer == "Alpha/a" && Missing == "own"
		}),

		"Alpha/a requiring its own key is unresolved: {:?}",

		Resolution.Unresolved
	);

	assert_eq!(
		Resolution
			.Resolved
			.iter()
			.find(|Each| Each.Requirer == "Mid/m" && Each.Key == "own")
			.expect("Mid/m resolves own from Alpha/a")
			.Providers,

		vec!["Alpha/a".to_string()]
	);

	assert_eq!(Resolution.Unresolved_Keys(), vec!["own".to_string()]);
}

use Composite::Vocabulary::Export::Export::Struct as Export;

use Exchange::Resolve;
