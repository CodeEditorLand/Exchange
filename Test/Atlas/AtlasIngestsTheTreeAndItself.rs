//! # Exchange::Test::Atlas::AtlasIngestsTheTreeAndItself: the tree and itself are ingested
//!
//! ## Contract
//!
//! - `Atlas::Fn` MUST walk the real tree into Directory/File/Declaration nodes,
//!   add the Exchange dialect/export catalog and `Land/Self`, and pass
//!   `Composite::Structure::Atlas::Atlas::AtlasAtlas::Check`.
//! - The atlas MUST contain Exchange's own sources (self-representation) and
//!   its catalog nodes.
//!
//! ## Limits
//!
//! - Reads the real tree; node counts grow as files grow.
//! - Semantic coverage is the Exchange catalog, assembly facts, Store families
//!   and Element Atlas node declarations; other internal graphs stay
//!   structural.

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
		Each.Find("Land/Substrate/Composite/Source/Structure/Atlas.rs")
			.is_some(),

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

	let Air = Each
		.Find("Land/Element/Exchange/Catalog/Assembly/Air")
		.expect("Air's assembly is a semantic Element node");

	assert_eq!(Air.Body.Kind, "Element");

	assert!(
		Air.Body.Attributes.iter().any(|(Key, Value)| {
			Key.as_str() == "dialect" && Value.as_str() == "air.assembly"
		}),

		"Air names its assembly dialect: {:?}",

		Air.Body.Attributes
	);

	assert!(
		Air.Body.Attributes.iter().any(|(Key, Value)| {
			Key.as_str() == "source"
				&& Value.as_str()

					== "Land/Element/Air/Configuration/Source/Assembly.rs"
		}),

		"Air is connected to its Assembly.rs source: {:?}",

		Air.Body.Attributes
	);

	assert!(
		Each.Find("Land/Element/Exchange/Catalog/Assembly/Air/Material/Daemon")
			.is_some(),

		"Air's materials are semantic Material nodes"
	);

	assert!(
		Each.Find(
			"Land/Element/Exchange/Catalog/Assembly/Air/Capability/daemon"
		)
		.is_some(),

		"Air's capabilities are semantic Capability nodes"
	);

	let Clock = Each
		.Find("Land/Element/Exchange/Catalog/Assembly/Air/Requirement/clock")
		.expect("Air's clock requirement is a semantic Requirement node");

	assert!(
		Clock.Body.Attributes.iter().any(|(Key, Value)| {
			Key.as_str() == "status" && Value.as_str() == "unresolved"
		}),

		"clock has no provider export: {:?}",

		Clock.Body.Attributes
	);

	assert!(
		Clock.Body.Attributes.iter().any(|(Key, Value)| {
			Key.as_str() == "providers" && Value.is_empty()
		}),

		"an unresolved requirement names no providers: {:?}",

		Clock.Body.Attributes
	);

	assert!(
		Each.Depth("Land/Element/Exchange/Catalog/Dialect/rest.assembly")
			.unwrap_or(0)
			>= 4
	);

	assert_eq!(Checks::Atlas::Atlas_Checks::Fn(Each).len(), Each.Count());

	Checks::Atlas::Atlas_Coverage::Fn(Each)
		.expect("atlas checks cover the tree");
}

use Exchange::Checks;
