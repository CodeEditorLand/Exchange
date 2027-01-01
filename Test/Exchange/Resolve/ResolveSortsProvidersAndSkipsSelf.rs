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
		.Body.Resolved
		.iter()
		.find(|Each| Each.Body.Requirer == "Alpha/a" && Each.Body.Key == "key")
		.expect("Alpha/a resolves key from the other Elements");

	assert!(Key.Validate().is_ok());

	assert_eq!(
		Key.Body.Providers,

		vec!["Beta/b".to_string(), "Zeta/z".to_string()],

		"providers are sorted by export id and exclude Alpha/a itself"
	);

	assert!(
		!Key.Body.Providers.iter().any(|Each| Each == "Alpha/a"),

		"an export never resolves its own Provides: {:?}",

		Key.Body.Providers
	);

	assert!(
		Resolution.Body.Unresolved.iter().any(|(Requirer, Missing)| {
			Requirer == "Alpha/a" && Missing == "own"
		}),

		"Alpha/a requiring its own key is unresolved: {:?}",

		Resolution.Body.Unresolved
	);

	assert_eq!(
		Resolution
			.Body.Resolved
			.iter()
			.find(|Each| Each.Body.Requirer == "Mid/m" && Each.Body.Key == "own")
			.expect("Mid/m resolves own from Alpha/a")
			.Body.Providers,

		vec!["Alpha/a".to_string()]
	);

	assert_eq!(
		Resolve::Resolution::Unresolved_Keys::Fn(&Resolution),

		vec!["own".to_string()]
	);
}

use Composite::Vocabulary::Export::Export::ExportExport as Export;

use Exchange::Resolve;
