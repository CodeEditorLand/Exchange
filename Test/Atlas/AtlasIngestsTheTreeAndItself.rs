//! # Exchange::Test::Atlas::AtlasIngestsTheTreeAndItself: the tree and itself are ingested
//!
//! ## Contract
//!
//! - `Atlas::Fn` MUST walk the real tree into Directory/File/Declaration nodes,
//!   add the Exchange dialect/export catalog and `Land/Self`, and pass
//!   `Composite::Structure::Atlas::Atlas::Struct::Check`.
//! - The atlas MUST contain Exchange's own sources (self-representation) and
//!   its catalog nodes.
//!
//! ## Limits
//!
//! - Reads the real tree; node counts grow as files grow.
//! - Structural plus declaration-level only; no semantic per-Element graph yet.

/// The atlas ingests the tree and itself, and the generated checks cover it.
#[test]
fn Fn() {
	let Each = crate::Support::Ingested::Fn();

	Each.Check().expect("atlas checks");

	assert!(Each.Count() > 500, "atlas has the whole tree: {}", Each.Count());

	assert!(Each.Find("Land").is_some());

	assert!(
		Each.Find("Land/Element/Exchange/Configuration/Source/Atlas.rs")
			.is_some(),
		"the ingestor is represented"
	);

	assert!(
		Each.Find("Land/Element/Exchange/Configuration/Source/Checks.rs")
			.is_some(),
		"the check generator is represented"
	);

	assert!(
		Each.Find("Land/Substrate/Composite/Source/Structure/Atlas.rs").is_some(),
		"the atlas model is represented"
	);

	assert!(Each.Find("Land/Self").is_some());

	assert!(Each.Find("Land/Element/Exchange/Catalog").is_some());

	assert!(
		Each.Find("Land/Element/Exchange/Catalog/Dialect/rest.assembly")
			.is_some(),
		"Rest's assembly dialect is nested"
	);

	assert!(
		Each.Find("Land/Element/Exchange/Catalog/Export/Rest/transform")
			.is_some(),
		"Rest's capability export is nested"
	);

	assert!(
		Each.Find("Land/Substrate/Store/Catalog/Family/Export").is_some(),
		"Store families are a semantic layer"
	);

	assert!(
		Each.Find("Rest.Watch").is_some(),
		"the Watch state machine is connected to Machine.rs"
	);

	assert!(
		Each.Find("Rest.Watch.Transition.Idle.Start").is_some(),
		"Watch transitions are nested"
	);

	assert!(
		Each.Find("Mountain.Wiring").is_some(),
		"the Mountain wiring graph is connected to Wiring.rs"
	);

	assert!(
		Each.Find("Mountain.Wiring.Node.Tile").is_some(),
		"Mountain wiring nodes are nested"
	);

	assert!(
		Each.Depth("Land/Element/Exchange/Catalog/Dialect/rest.assembly")
			.unwrap_or(0)
			>= 4
	);

	let Checks = Checks::Atlas::Atlas_Checks::Fn(Each);

	assert_eq!(Checks.len(), Each.Count());

	Checks::Atlas::Atlas_Coverage::Fn(Each)
		.expect("atlas checks cover the tree");
}

use Exchange::Checks;
