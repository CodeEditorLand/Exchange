//! # LibraryExchange::Recurse: reverse-project a proposal into the codebase
//!
//! ## Contract
//!
//! - `Fn(<Proposal>, <Root>) -> Result<Reading::Struct, String>`: compares the
//!   proposal's dialects, exports and Atlas nodes against the current dialect
//!   catalog, projected exports, Store families, Element Atlas nodes and the
//!   Exchange assembly semantic catalog.
//! - The reading classifies the placement (`state-machine`, `mlir-component`,
//!   `store-family`, `mlir-guard`, `element`, `substrate` or `keep-local`),
//!   lists reused, overlapping, conflicting, new and unresolved artifacts,
//!   impacted existing exports/nodes, and the number of generated checks.
//! - `MUST` resolve a proposal export's `Requires` against the `Provides` of
//!   existing exports and other proposal exports, never against its own
//!   `Provides`; a miss is reported as `requires:<key>`.
//! - `MUST` report a new proposal node whose parent is not an existing semantic
//!   node, a catalog id, another proposed node or a real path under the root as
//!   `parent:<node-id>:<parent-id>` in `Unresolved`.
//! - `Proposals::Fn(<Root>) -> Result<Vec<Proposal>, String>`: read every
//!   `Element/Exchange/Proposal/*.proposal` file.
//! - `Read_All::Fn(<Root>) -> Result<Vec<Reading::Struct>, String>`: read every
//!   proposal directory entry and return its reading.
//! - `MUST` reuse the existing descriptors, checks and semantic node builders;
//!   no second dialect, export, family or check definition lives here.
//!
//! ## Limits
//!
//! - Existing nodes are the Element Atlas nodes, the Store family semantic
//!   nodes and the Exchange assembly semantic nodes; the full file/declaration
//!   Atlas is not scanned. A proposed parent is accepted when its
//!   `Land/<relative>` id names an existing path under the root.
//! - `Recurse::Fn` returns an in-memory reading; `Publish::Readings::Fn` (and
//!   `CLI::Run::Artifact::Publish`) persists proposals and readings as
//!   `Store::Interface::Proposal` and `Store::Interface::Reading` rows. There
//!   is no lifecycle state machine and no read-back comparison here yet.
//! - No mutation: a proposal never edits the codebase.

/// Reverse-project one proposal against the current tree.
pub fn Fn(Proposal:&Proposal, Root:&Path) -> Result<Reading::Struct, String> {
	Proposal.Check()?;

	let Declarations = crate::Scan::Fn(Root)?;

	let Existing_Dialects = crate::Dialects::All::Fn(&Declarations, Root)?;

	let Existing_Exports = crate::Project::Fn(&Declarations, Root)?;

	let Element_Nodes = crate::Atlas::Atlas_Nodes::Fn(Root)?;

	let Store_Nodes = crate::Atlas::Store_Family_Nodes::Fn();

	let Assembly_Nodes = crate::Atlas::Assembly_Nodes::Fn(
		Root,
		&Declarations,
		&Existing_Exports,
	);

	let mut Existing_Nodes:BTreeMap<String, Node> = BTreeMap::new();

	for Each in Element_Nodes
		.into_iter()
		.chain(Store_Nodes.into_iter())
		.chain(Assembly_Nodes.into_iter())
	{
		Existing_Nodes.insert(Each.ID.clone(), Each);
	}

	let mut Catalog_IDs:BTreeSet<String> = BTreeSet::new();

	Catalog_IDs.insert(String::from("Land/Element/Exchange/Catalog"));

	Catalog_IDs.insert(String::from("Land/Substrate/Store/Catalog"));

	for Each in &Existing_Dialects {
		Catalog_IDs.insert(format!(
			"Land/Element/Exchange/Catalog/Dialect/{}",
			Each.Name
		));
	}

	for Each in &Existing_Exports {
		Catalog_IDs.insert(format!(
			"Land/Element/Exchange/Catalog/Export/{}",
			Each.ID
		));
	}

	let Proposal_Dialects:BTreeSet<&str> =
		Proposal.Dialects.iter().map(|Each| Each.Name.as_str()).collect();

	let Parent_Is_Real = |Parent:&str| -> bool {
		Parent
			.strip_prefix("Land/")
			.map(|Relative| Root.join(Relative).exists())
			.unwrap_or(false)
	};

	let mut Reuse:BTreeSet<String> = BTreeSet::new();

	let mut Overlaps:BTreeSet<String> = BTreeSet::new();

	let mut Conflicts:BTreeSet<String> = BTreeSet::new();

	let mut Additions:BTreeSet<String> = BTreeSet::new();

	let mut Unresolved:BTreeSet<String> = BTreeSet::new();

	let mut Impact:BTreeSet<String> = BTreeSet::new();

	for Each in &Proposal.Dialects {
		let Key = format!("dialect:{}", Each.Name);

		match Existing_Dialects.iter().find(|Other| Other.Name == Each.Name) {
			Some(Other) if Other == Each => {
				Reuse.insert(Key);
			},

			Some(_) => {
				Conflicts.insert(Key);
			},

			None => {
				Additions.insert(Key);
			},
		}
	}

	for Each in &Proposal.Exports {
		let Key = format!("export:{}", Each.ID);

		match Existing_Exports.iter().find(|Other| Other.ID == Each.ID) {
			Some(Other) if Other == Each => {
				Reuse.insert(Key);
			},

			Some(_) => {
				Conflicts.insert(Key);
			},

			None => {
				if let Some(Other) = Existing_Exports.iter().find(|Other| {
					Other.Dialect == Each.Dialect
						&& Other.Operation == Each.Operation
						&& Other.ID != Each.ID
				}) {
					Overlaps
						.insert(format!("{Key} overlaps export:{}", Other.ID));

					Impact.insert(Other.ID.clone());
				} else {
					Additions.insert(Key);
				}
			},
		}

		match Existing_Dialects
			.iter()
			.find(|Other| Other.Name == Each.Dialect)
			.or_else(|| {
				Proposal
					.Dialects
					.iter()
					.find(|Other| Other.Name == Each.Dialect)
			}) {
			Some(Dialect) if Dialect.Has(&Each.Operation) => {},

			Some(_) => {
				Unresolved.insert(format!(
					"operation:{}:{}",
					Each.Dialect, Each.Operation
				));
			},

			None => {
				Unresolved.insert(format!("dialect:{}", Each.Dialect));
			},
		}

		for Requirement in &Each.Requires {
			let Resolved = Existing_Exports
				.iter()
				.chain(Proposal.Exports.iter())
				.any(|Other| {
					Other.ID != Each.ID && Other.Provides.contains(Requirement)
				});

			if !Resolved {
				Unresolved.insert(format!("requires:{Requirement}"));
			}
		}

		for Other in &Existing_Exports {
			if Other.Dialect == Each.Dialect {
				Impact.insert(Other.ID.clone());
			}
		}
	}

	for Each in &Proposal.Nodes {
		let Key = format!("node:{}", Each.ID);

		if let Some(Other) = Existing_Nodes.get(&Each.ID) {
			if Other == Each {
				Reuse.insert(Key);
			} else {
				Conflicts.insert(Key);
			}
		} else if Catalog_IDs.contains(&Each.ID) {
			Reuse.insert(Key);
		} else {
			Additions.insert(Key);

			if let Some(Parent) = &Each.Parent {
				let Known = Existing_Nodes.contains_key(Parent)
					|| Catalog_IDs.contains(Parent)
					|| Proposal.Nodes.iter().any(|Other| &Other.ID == Parent)
					|| Parent_Is_Real(Parent);

				if Known {
					Impact.insert(Parent.clone());
				} else {
					Unresolved.insert(format!("parent:{}:{}", Each.ID, Parent));
				}
			}
		}

		for Other in Existing_Nodes.values() {
			if Other.Parent.as_deref() == Some(Each.ID.as_str()) {
				Impact.insert(Other.ID.clone());
			}
		}
	}

	let mut Checks:Vec<String> = Vec::new();

	for Each in crate::Checks::Compatibility::Dialect_Compatibility::Fn(
		&Proposal.Dialects,
	) {
		Checks.push(format!(
			"dialect:{}:{}:{}",
			Each.Dialect,
			Each.Consumer.Text(),
			Each.Provider.Text()
		));
	}

	for Each in
		crate::Checks::Conformance::Export_Conformance::Fn(&Proposal.Exports)
	{
		Checks.push(format!(
			"export:{}:{}:{}",
			Each.ID, Each.Dialect, Each.Operation
		));
	}

	for Each in &Proposal.Nodes {
		Checks.push(format!("node:{}:coverage", Each.ID));
	}

	Checks.sort();

	Checks.dedup();

	let mut Reading = Reading::Struct {
		Proposal:Proposal.ID.clone(),

		Placement:Classify::Fn(Proposal),

		Reuse:Reuse.into_iter().collect(),

		Overlaps:Overlaps.into_iter().collect(),

		Conflicts:Conflicts.into_iter().collect(),

		Additions:Additions.into_iter().collect(),

		Unresolved:Unresolved.into_iter().collect(),

		Impact:Impact.into_iter().collect(),

		Checks,

		Digest:String::new(),
	};

	Reading.Digest = Digest_Of::Fn(&Reading.Text());

	Ok(Reading)
}

pub mod Classify;

pub mod Proposals;

pub mod Read_All;

pub mod Reading;

use std::{
	collections::{BTreeMap, BTreeSet},
	path::Path,
};

use Composite::{
	Foundation::Seal::Digest_Of,
	Structure::{
		Atlas::Node::Struct as Node,
		Proposal::Proposal::Struct as Proposal,
	},
};
