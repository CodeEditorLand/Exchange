//! # Exchange::Test::Atlas::AssemblyNodesResolveRequiresAgainstOtherElements: assembly nodes resolve providers
//!
//! ## Contract
//!
//! - `Atlas::Assembly_Nodes::Fn` MUST emit one `Element` node per declaration
//!   with `Material`, `Capability` and `Requirement` children, and resolve each
//!   `Requires` key against the `Provides` of exports owned by other Elements.
//! - A requirement provided only by its own Element MUST stay unresolved; a
//!   requirement provided by another Element's custom export MUST resolve.
//! - Every emitted node MUST pass `Node::Check` and form a valid atlas.
//!
//! ## Limits
//!
//! - Pure synthetic declarations and exports; no filesystem walk.

/// Assembly semantic nodes resolve cross-Element providers and never self.
#[test]
fn Fn() {

	let Declarations = vec![
		DeclarationRow::From_Body(
			"Alpha".to_string(),

			Declaration {
				Element: "Alpha".to_string(),

				Materials: vec![MaterialRow::From_Body(
					"Compiler".to_string(),

					Material {
						Name: "Compiler".to_string(),

						Division: "Notation".to_string(),

						Operation: "Convert".to_string(),

						Input: "source".to_string(),

						Output: "output".to_string(),
					},
				)],

				Requires: vec![
					"beta".to_string(),
					"host-only".to_string(),
					"alpha".to_string(),
				],

				Provides: vec!["alpha".to_string()],

				Source: "Element/Alpha/Configuration/Source/Assembly.rs"
					.to_string(),
			},
		),

		DeclarationRow::From_Body(
			"Beta".to_string(),

			Declaration {
				Element: "Beta".to_string(),

				Materials: vec![],

				Requires: vec!["alpha".to_string()],

				Provides: vec!["beta".to_string()],

				Source: "Element/Beta/Configuration/Source/Assembly.rs"
					.to_string(),
			},
		),
	];

	let Exports = vec![
		Export::New(
			"Alpha/alpha",

			"Alpha",

			"alpha.assembly",

			"capability",

			"Composite/Assembly",

			"0.0.1",

			&[],

			&[],

			&["beta", "host-only", "alpha"],

			&["alpha"],

			"Element/Alpha/Configuration/Source/Assembly.rs",
		),

		Export::New(
			"Beta/beta",

			"Beta",

			"beta.assembly",

			"capability",

			"Composite/Assembly",

			"0.0.1",

			&[],

			&[],

			&["alpha"],

			&["beta"],

			"Element/Beta/Configuration/Source/Assembly.rs",
		),

		Export::New(
			"Gamma/gamma",

			"Gamma",

			"gamma.custom",

			"gamma",

			"Composite/Dialect",

			"0.1",

			&[],

			&[],

			&[],

			&["host-only"],

			"Element/Gamma/Configuration/Source/Export.rs",
		),
	];

	let mut All: Vec<Node> = vec![
		Node::New::Fn("Land", "Workspace", None, &[]),

		Node::New::Fn("Land/Element", "Directory", Some("Land"), &[]),

		Node::New::Fn(
			"Land/Element/Exchange",

			"Directory",

			Some("Land/Element"),

			&[],
		),

		Node::New::Fn(
			"Land/Element/Exchange/Catalog",

			"Catalog",

			Some("Land/Element/Exchange"),

			&[],
		),
	];

	All.extend(Exchange::Atlas::Assembly_Nodes::Fn(
		&crate::Support::Root::Fn(),

		&Declarations,

		&Exports,
	));

	let Atlas = Model::New(All).expect("assembly nodes form a valid atlas");

	let Alpha = Atlas
		.Find("Land/Element/Exchange/Catalog/Assembly/Alpha")
		.expect("Alpha Element node");

	assert_eq!(Alpha.Body.Kind, "Element");

	for (Key, Value) in [
		("dialect", "alpha.assembly"),

		("materials", "1"),

		("provides", "alpha"),

		("requires", "beta;host-only;alpha"),

		("source", "Land/Element/Alpha/Configuration/Source/Assembly.rs"),

		("version", "0.0.1"),
	] {
		assert!(
			Alpha.Body.Attributes.iter().any(|(Each, Found)| {
				Each.as_str() == Key && Found.as_str() == Value
			}),

			"Alpha attribute {Key} should be {Value}: {:?}",

			Alpha.Body.Attributes
		);
	}

	let Compiler = Atlas
		.Find("Land/Element/Exchange/Catalog/Assembly/Alpha/Material/Compiler")
		.expect("Alpha material node");

	assert_eq!(Compiler.Body.Kind, "Material");

	for (Key, Value) in [
		("division", "Notation"),

		("input", "source"),

		("operation", "Convert"),

		("output", "output"),
	] {
		assert!(
			Compiler.Body.Attributes.iter().any(|(Each, Found)| {
				Each.as_str() == Key && Found.as_str() == Value
			}),

			"Compiler attribute {Key} should be {Value}: {:?}",

			Compiler.Body.Attributes
		);
	}

	assert!(
		Atlas
			.Find(
				"Land/Element/Exchange/Catalog/Assembly/Alpha/Capability/alpha"
			)
			.is_some(),

		"Alpha capability node"
	);

	for (Key, Status, Providers) in [
		("beta", "resolved", "Beta/beta"),

		("host-only", "resolved", "Gamma/gamma"),

		("alpha", "unresolved", ""),
	] {
		let Requirement = Atlas
			.Find(&format!(
				"Land/Element/Exchange/Catalog/Assembly/Alpha/Requirement/{Key}"
			))
			.unwrap_or_else(|| panic!("Alpha requirement {Key}"));

		assert_eq!(Requirement.Body.Kind, "Requirement");

		for (Name, Value) in
			[("key", Key), ("providers", Providers), ("status", Status)]
		{
			assert!(
				Requirement.Body.Attributes.iter().any(|(Each, Found)| {
					Each.as_str() == Name && Found.as_str() == Value
				}),

				"requirement {Key} attribute {Name} should be {Value}: {:?}",

				Requirement.Body.Attributes
			);
		}
	}

	let Beta_Alpha = Atlas
		.Find("Land/Element/Exchange/Catalog/Assembly/Beta/Requirement/alpha")
		.expect("Beta requirement alpha");

	assert!(
		Beta_Alpha.Body.Attributes.iter().any(|(Key, Value)| {
			Key.as_str() == "status" && Value.as_str() == "resolved"
		}),

		"Beta resolves alpha from Alpha: {:?}",

		Beta_Alpha.Body.Attributes
	);

	assert!(
		Beta_Alpha.Body.Attributes.iter().any(|(Key, Value)| {
			Key.as_str() == "providers" && Value.as_str() == "Alpha/alpha"
		}),

		"Beta names Alpha/alpha as provider: {:?}",

		Beta_Alpha.Body.Attributes
	);

	Atlas.Check().expect("assembly atlas checks");
}

use Composite::{
	Structure::Atlas::{Atlas::AtlasAtlas as Model, Node},
	Vocabulary::Export::Export::ExportExport as Export,
};

use Exchange::Declare::Contract::{
	Declaration::{ContractDeclaration as Declaration, DeclarationRow},
	Material::{ContractMaterial as Material, MaterialRow},
};
