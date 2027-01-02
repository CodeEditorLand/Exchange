//! # LibraryExchange::Recurse: reverse-project a proposal into the codebase
//!
//! ## Contract
//!
//! - `Fn(<Proposal>, <Root>) -> Result<Reading::ReadingRow, String>`: compares
//!   the proposal's dialects, exports and Atlas nodes against the current
//!   dialect catalog, projected exports, Store families, Element Atlas nodes
//!   and the Exchange assembly semantic catalog.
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
//! - `Read_All::Fn(<Root>) -> Result<Vec<Reading::ReadingRow>, String>`: read
//!   every proposal directory entry and return its reading.
//! - `MUST` reuse the existing descriptors, checks and semantic node builders;
//!   no second dialect, export, family or check definition lives here.
//!
//! ## Limits
//!
//! - Existing nodes are the Element Atlas nodes, the Store family semantic
//!   nodes and the Exchange assembly semantic nodes; the full file/declaration
//!   Atlas is not scanned. A proposed parent is accepted when its
//!   `Land/<relative>` id names an existing path under the root, resolved
//!   through the canonical `Store::Derived::SourceInventory::File_Facts::Exists`
//!   path fact.
//! - `Recurse::Fn` returns an in-memory reading; `Publish::Readings::Fn` (and
//!   `CLI::Run::Artifact::Publish`) persists proposals and readings as
//!   `Store::Interface::Proposal` and `Store::Interface::Reading` rows. There
//!   is no lifecycle state machine and no read-back comparison here yet.
//! - No mutation: a proposal never edits the codebase.

/// Reverse-project one proposal against the current tree.
pub fn Fn(
	Proposal: &Proposal::Struct,

	Root: &Path,
) -> Result<Reading::ReadingRow, String> {
	Proposal::Check::Fn(Proposal)?;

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

	let mut Existing_Nodes: BBTreeMap<String, Node::Struct> = BBTreeMap::new();

	for Each in Element_Nodes
		.into_iter()
		.chain(Store_Nodes.into_iter())
		.chain(Assembly_Nodes.into_iter())
	{
		Existing_Nodes.insert(Each.Body.ID.clone(), Each);
	}

	let mut Catalog_IDs: BBTreeSet<String> = BBTreeSet::new();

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

	let Proposal_Dialects: BBTreeSet<&str> =
		Proposal.Body.Dialects.iter().map(|Each| Each.Name.as_str()).collect();

	let Parent_Is_Real = |Parent: &str| -> bool {
		Parent
			.strip_prefix("Land/")
			.map(|Relative| {
				Store::Derived::SourceInventory::File_Facts::Exists(Root, Relative)
			})
			.unwrap_or(false)
	};

	let mut Reuse: BBTreeSet<String> = BBTreeSet::new();

	let mut Overlaps: BBTreeSet<String> = BBTreeSet::new();

	let mut Conflicts: BBTreeSet<String> = BBTreeSet::new();

	let mut Additions: BBTreeSet<String> = BBTreeSet::new();

	let mut Unresolved: BBTreeSet<String> = BBTreeSet::new();

	let mut Impact: BBTreeSet<String> = BBTreeSet::new();

	for Each in &Proposal.Body.Dialects {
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

	for Each in &Proposal.Body.Exports {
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
					.Body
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
			if !Existing_Exports.iter().chain(Proposal.Body.Exports.iter()).any(
				|Other| {
					Other.ID != Each.ID && Other.Provides.contains(Requirement)
				},
			) {
				Unresolved.insert(format!("requires:{Requirement}"));
			}
		}

		for Other in &Existing_Exports {
			if Other.Dialect == Each.Dialect {
				Impact.insert(Other.ID.clone());
			}
		}
	}

	for Each in &Proposal.Body.Nodes {
		let Key = format!("node:{}", Each.Body.ID);

		if let Some(Other) = Existing_Nodes.get(&Each.Body.ID) {
			if Other == Each {
				Reuse.insert(Key);
			} else {
				Conflicts.insert(Key);
			}
		} else if Catalog_IDs.contains(&Each.Body.ID) {
			Reuse.insert(Key);
		} else {
			Additions.insert(Key);

			if let Some(Parent) = &Each.Body.Parent {
				if Existing_Nodes.contains_key(Parent)
					|| Catalog_IDs.contains(Parent)
					|| Proposal
						.Body
						.Nodes
						.iter()
						.any(|Other| &Other.Body.ID == Parent)
					|| Parent_Is_Real(Parent)
				{
					Impact.insert(Parent.clone());
				} else {
					Unresolved
						.insert(format!("parent:{}:{}", Each.Body.ID, Parent));
				}
			}
		}

		for Other in Existing_Nodes.values() {
			if Other.Body.Parent.as_deref() == Some(Each.Body.ID.as_str()) {
				Impact.insert(Other.Body.ID.clone());
			}
		}
	}

	let mut Checks: Vec<String> = Vec::new();

	for Each in crate::Checks::Compatibility::Dialect_Compatibility::Fn(
		&Proposal.Body.Dialects,
	) {
		Checks.push(format!(
			"dialect:{}:{}:{}",
			Each.Body.Dialect,
			Each.Body.Consumer.Text(),
			Each.Body.Provider.Text()
		));
	}

	for Each in crate::Checks::Conformance::Export_Conformance::Fn(
		&Proposal.Body.Exports,
	) {
		Checks.push(format!(
			"export:{}:{}:{}",
			Each.Body.ID, Each.Body.Dialect, Each.Body.Operation
		));
	}

	for Each in &Proposal.Body.Nodes {
		Checks.push(format!("node:{}:coverage", Each.Body.ID));
	}

	Checks.sort();

	Checks.dedup();

	let mut Reading = Reading::ReadingRow::From_Body(
		Proposal.Body.ID.clone(),
		Reading::RecurseReading {
			Proposal: Proposal.Body.ID.clone(),

			Placement: Classify::Fn(Proposal),

			Reuse: Reuse.into_iter().collect(),

			Overlaps: Overlaps.into_iter().collect(),

			Conflicts: Conflicts.into_iter().collect(),

			Additions: Additions.into_iter().collect(),

			Unresolved: Unresolved.into_iter().collect(),

			Impact: Impact.into_iter().collect(),

			Checks,

			Digest: String::new(),
		},
	);

	Reading.Body.Digest =
		Digest_Of::Fn(&crate::Recurse::Reading::Text::Fn(&Reading));

	Ok(Reading)
}

pub mod Classify;

pub mod Proposals;

pub mod Read_All;

pub mod Reading;

use std::path::Path;

use bbtree::unsync::{BBTreeMap, BBTreeSet};
use Composite::{
	Foundation::Seal::Digest_Of,
	Structure::{Atlas::Node, Proposal::Proposal},
};
