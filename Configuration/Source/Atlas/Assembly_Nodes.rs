//! # LibraryExchange::Atlas::Assembly_Nodes: Element assembly semantic nodes
//!
//! ## Contract
//!
//! - `Fn(<Root>, <Declarations>, <Exports>) -> Vec<Node>`: one `Element` node
//!   per scanned Element assembly under
//!   `Land/Element/Exchange/Catalog/Assembly/<Element>`, with `Material`,
//!   `Capability` and `Requirement` children.
//! - `MUST` derive every node from the scanned declarations and projected
//!   exports; no Element list is hand-maintained.
//! - `MUST` resolve each Element `Requires` key against the `Provides` of every
//!   projected export owned by another Element; a resolved `Requirement` names
//!   its sorted provider export ids joined with `;`, an unresolved one carries
//!   `status=unresolved` and an empty `providers`.
//! - `MUST` join every list attribute with `;` (never `,`), because the atlas
//!   text format splits attributes on commas.
//!
//! ## Limits
//!
//! - Assembly facts only: capabilities, materials, requirements and their
//!   cross-Element providers; per-Element internal graphs still come from
//!   `AtlasNodes.rs`/`.ts` declarations when present.
//! - Versioned compatibility and host-level providers are not modelled here;
//!   resolution mirrors `Resolve::Fn` (global provider keys, never self).

/// Build the Element assembly semantic nodes.
pub fn Fn(
	Root:&Path,

	Declarations:&[Declaration],

	Exports:&[Export],
) -> Vec<Node::Struct> {

	let Catalog = "Land/Element/Exchange/Catalog";

	let mut Out:Vec<Node::Struct> = Vec::new();

	for Each in Declarations {
		let Base = format!("{Catalog}/Assembly/{}", Each.Body.Element);

		let Dialect = crate::Dialects::Name::Fn(&Each.Body.Element);

		let Materials = Each.Body.Materials.len().to_string();

		let Provides = Each.Body.Provides.join(";");

		let Requires = Each.Body.Requires.join(";");

		let Source = super::Node_ID::Fn(&Each.Body.Source, Root);

		Out.push(Node::New::Fn(
			&Base,

			"Element",

			Some(Catalog),

			&[
				("dialect", &Dialect),

				("materials", &Materials),

				("provides", &Provides),

				("requires", &Requires),

				("source", &Source),

				("version", crate::Project::Version::Const),
			],
		));

		for Material in &Each.Body.Materials {
			Out.push(Node::New::Fn(
				&format!("{Base}/Material/{}", Material.Body.Name),

				"Material",

				Some(&Base),

				&[
					("division", &Material.Body.Division),

					("input", &Material.Body.Input),

					("operation", &Material.Body.Operation),

					("output", &Material.Body.Output),
				],
			));
		}

		for Key in &Each.Body.Provides {
			Out.push(Node::New::Fn(
				&format!("{Base}/Capability/{Key}"),

				"Capability",

				Some(&Base),

				&[("key", Key.as_str()), ("requires", &Requires)],
			));
		}

		for Key in &Each.Body.Requires {
			let mut Providers:Vec<String> = Exports
				.iter()
				.filter(|Other| {
					Other.Owner != Each.Body.Element && Other.Provides.contains(Key)
				})
				.map(|Other| Other.ID.clone())
				.collect();

			Providers.sort();

			Providers.dedup();

			let Status =
				if Providers.is_empty() { "unresolved" } else { "resolved" };

			let Joined = Providers.join(";");

			Out.push(Node::New::Fn(
				&format!("{Base}/Requirement/{Key}"),

				"Requirement",

				Some(&Base),

				&[
					("key", Key.as_str()),

					("providers", &Joined),

					("status", Status),
				],
			));
		}
	}

	Out
}

use std::path::Path;

use Composite::{
	Structure::Atlas::Node,
	Vocabulary::Export::Export::ExportExport as Export,
};

use crate::Declare::Contract::Declaration::DeclarationRow as Declaration;
