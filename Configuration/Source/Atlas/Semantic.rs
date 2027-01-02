//! # LibraryExchange::Atlas::Semantic: Exchange and Store catalog nodes
//!
//! ## Contract
//!
//! - `Fn(Root, Nodes) -> Result<(), String>`: add the Exchange dialect/export
//!   catalog and the Element assembly catalog (materials, capabilities and
//!   resolved requirements) under `Land/Element/Exchange/Catalog`, and the
//!   Store family catalog under `Land/Substrate/Store/Catalog`.
//!
//! ## Limits
//!
//! - Adds nodes only when the owner node already exists in `Nodes`.
//! - Assembly requirements resolve against the projected exports' `Provides`
//!   only; host-level providers stay unresolved.

/// Add the Exchange dialect/export catalog under
/// `Land/Element/Exchange/Catalog`.
pub(super) fn Fn(
	Root: &Path,

	Nodes: &mut Vec<Node::Struct>,
) -> Result<(), String> {
	let Declarations = crate::Scan::Fn(Root)?;

	let Dialects = crate::Dialects::All::Fn(&Declarations, Root)?;

	let Exports = crate::Project::Fn(&Declarations, Root)?;

	let mut Dialect_Sources: BBTreeMap<String, String> = BBTreeMap::new();

	for Each in &Declarations {
		Dialect_Sources.insert(
			crate::Dialects::Name::Fn(&Each.Body.Element),
			Node_ID::Fn(&Each.Body.Source, Root),
		);
	}

	for Each in crate::Dialects::Custom::Fn(Root)? {
		Dialect_Sources.insert(
			Each.Body.Dialect.Name.clone(),
			Node_ID::Fn(&Each.Body.Source, Root),
		);
	}

	let Owner = "Land/Element/Exchange";

	if Nodes.iter().any(|Each| Each.Body.ID == Owner) {
		let Catalog = format!("{Owner}/Catalog");

		Nodes.push(Node::New::Fn(
			&Catalog,
			"Catalog",
			Some(Owner),
			&[("model", "Exchange::Dialects")],
		));

		for Each in &Dialects {
			let Dialect = format!("{Catalog}/Dialect/{}", Each.Name);

			let mut Attributes: Vec<(&str, &str)> =
				vec![("version", &Each.Version)];

			if let Some(Source) = Dialect_Sources.get(&Each.Name) {
				Attributes.push(("source", Source));
			}

			Nodes.push(Node::New::Fn(
				&Dialect,
				"Dialect",
				Some(&Catalog),
				&Attributes,
			));

			for Operation in &Each.Operations {
				Nodes.push(Node::New::Fn(
					&format!("{Dialect}/{Operation}"),
					"Operation",
					Some(&Dialect),
					&[],
				));
			}
		}

		for Each in &Exports {
			let Export = format!("{Catalog}/Export/{}", Each.ID);

			let Source = Node_ID::Fn(&Each.Source, Root);

			Nodes.push(Node::New::Fn(
				&Export,
				"Export",
				Some(&Catalog),
				&[
					("dialect", &Each.Dialect),
					("inputs", &Each.Inputs.join(";")),
					("operation", &Each.Operation),
					("outputs", &Each.Outputs.join(";")),
					("provides", &Each.Provides.join(";")),
					("requires", &Each.Requires.join(";")),
					("schema", &Each.Schema),
					("source", &Source),
					("version", &Each.Version),
				],
			));
		}

		Nodes.extend(super::Assembly_Nodes::Fn(Root, &Declarations, &Exports));
	}

	let Store_Owner = "Land/Substrate/Store";

	if Nodes.iter().any(|Each| Each.Body.ID == Store_Owner) {
		let Catalog = format!("{Store_Owner}/Catalog");

		Nodes.push(Node::New::Fn(
			&Catalog,
			"Catalog",
			Some(Store_Owner),
			&[("model", "Store::Foundation::Contracts::Family")],
		));

		Nodes.extend(Store_Family_Nodes::Fn());
	}

	Ok(())
}

use std::path::Path;

use bbtree::unsync::BBTreeMap;
use Composite::Structure::Atlas::Node;

use super::{Node_ID, Store_Family_Nodes};
