//! # LibraryExchange::Recurse: reverse-project a proposal into the codebase
//!
//! ## Contract
//!
//! - `Fn(<Proposal>, <Root>) -> Result<Reading, String>`: compares the
//!   proposal's dialects, exports and Atlas nodes against the current dialect
//!   catalog, projected exports, Store families and Element Atlas nodes.
//! - The reading classifies the placement (`state-machine`, `mlir-component`,
//!   `store-family`, `mlir-guard`, `element`, `substrate` or `keep-local`),
//!   lists reused, overlapping, conflicting, new and unresolved artifacts,
//!   impacted existing exports/nodes, and the number of generated checks.
//! - `MUST` reuse the existing descriptors, checks and semantic node builders;
//!   no second dialect, export, family or check definition lives here.
//!
//! ## Limits
//!
//! - Existing nodes are the Element Atlas nodes plus the Store family semantic
//!   nodes; the full file/declaration Atlas is not scanned.
//! - The reading is in memory and has no lifecycle state or persistence yet.
//! - No mutation: a proposal never edits the codebase.

use std::{
	collections::{BTreeMap, BTreeSet},
	path::Path,
};

use Composite::{Atlas::Node, Proposal::Proposal, Seal};

/// One proposal's reverse-projection reading.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reading {
	/// The proposal id.
	pub Proposal:String,

	/// The suggested promotion placement.
	pub Placement:String,

	/// Existing artifacts reused unchanged.
	pub Reuse:Vec<String>,

	/// Existing artifacts overlapped by a new proposal artifact.
	pub Overlaps:Vec<String>,

	/// Existing artifacts with the same key but a different definition.
	pub Conflicts:Vec<String>,

	/// Proposal artifacts not present in the current codebase.
	pub Additions:Vec<String>,

	/// Missing dialects, operations or required capabilities.
	pub Unresolved:Vec<String>,

	/// Existing exports/nodes impacted by the proposal.
	pub Impact:Vec<String>,

	/// The checks the proposal would generate.
	pub Checks:Vec<String>,

	/// SHA-256 over the reading text.
	pub Digest:String,
}

impl Reading {
	/// The reading's canonical text.
	pub fn Text(&self) -> String {
		let mut Lines:Vec<String> = vec![
			format!("Proposal|{}", self.Proposal),
			format!("Placement|{}", self.Placement),
			format!("Checks|{}", self.Checks.len()),
		];

		for (Label, Values) in [
			("Reuse", &self.Reuse),
			("Overlap", &self.Overlaps),
			("Conflict", &self.Conflicts),
			("Additions", &self.Additions),
			("Unresolved", &self.Unresolved),
			("Impact", &self.Impact),
		] {
			for Each in Values {
				Lines.push(format!("{Label}|{Each}"));
			}
		}

		for Each in &self.Checks {
			Lines.push(format!("Check|{Each}"));
		}

		Lines.join("\n")
	}
}

/// Reverse-project one proposal against the current tree.
pub fn Fn(Proposal:&Proposal, Root:&Path) -> Result<Reading, String> {
	Proposal.Check()?;

	let Declarations = crate::Scan::Fn(Root)?;

	let Existing_Dialects = crate::Dialects::All(&Declarations, Root)?;

	let Existing_Exports = crate::Project::Fn(&Declarations, Root)?;

	let Element_Nodes = crate::Atlas::Atlas_Nodes(Root)?;

	let Store_Nodes = crate::Atlas::Store_Family_Nodes();

	let mut Existing_Nodes:BTreeMap<String, Node> = BTreeMap::new();

	for Each in Element_Nodes.into_iter().chain(Store_Nodes.into_iter()) {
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

	let Provides:BTreeSet<&str> = Existing_Exports
		.iter()
		.flat_map(|Each| Each.Provides.iter().map(String::as_str))
		.chain(
			Proposal
				.Exports
				.iter()
				.flat_map(|Each| Each.Provides.iter().map(String::as_str)),
		)
		.collect();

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
				let Overlap = Existing_Exports.iter().find(|Other| {
					Other.Dialect == Each.Dialect
						&& Other.Operation == Each.Operation
						&& Other.ID != Each.ID
				});

				if let Some(Other) = Overlap {
					Overlaps
						.insert(format!("{Key} overlaps export:{}", Other.ID));

					Impact.insert(Other.ID.clone());
				} else {
					Additions.insert(Key);
				}
			},
		}

		let Defined = Existing_Dialects
			.iter()
			.find(|Other| Other.Name == Each.Dialect)
			.or_else(|| {
				Proposal
					.Dialects
					.iter()
					.find(|Other| Other.Name == Each.Dialect)
			});

		match Defined {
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
			if !Provides.contains(Requirement.as_str()) {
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
				if Existing_Nodes.contains_key(Parent)
					|| Catalog_IDs.contains(Parent)
				{
					Impact.insert(Parent.clone());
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

	for Each in crate::Checks::Dialect_Compatibility(&Proposal.Dialects) {
		Checks.push(format!(
			"dialect:{}:{}:{}",
			Each.Dialect,
			Each.Consumer.Text(),
			Each.Provider.Text()
		));
	}

	for Each in crate::Checks::Export_Conformance(&Proposal.Exports) {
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

	let mut Reading = Reading {
		Proposal:Proposal.ID.clone(),

		Placement:Classify(Proposal),

		Reuse:Reuse.into_iter().collect(),

		Overlaps:Overlaps.into_iter().collect(),

		Conflicts:Conflicts.into_iter().collect(),

		Additions:Additions.into_iter().collect(),

		Unresolved:Unresolved.into_iter().collect(),

		Impact:Impact.into_iter().collect(),

		Checks,

		Digest:String::new(),
	};

	Reading.Digest = Seal::Digest_Of(&Reading.Text());

	Ok(Reading)
}

/// Read every `Element/Exchange/Proposal/*.proposal` file.
pub fn Proposals(Root:&Path) -> Result<Vec<Proposal>, String> {
	let Dir = Root.join("Element").join("Exchange").join("Proposal");

	let mut Out:Vec<Proposal> = Vec::new();

	if !Dir.is_dir() {
		return Ok(Out);
	}

	for Entry in Hosted::Walk::Entries::Fn(&Dir) {
		if !Entry.is_file() {
			continue;
		}

		if Entry.extension().and_then(|Each| Each.to_str()) != Some("proposal")
		{
			continue;
		}

		let Text = Hosted::File::Read::Fn(&Entry)?;

		let Each = Proposal::Parse(&Text)
			.map_err(|Why| format!("{}: {Why}", Entry.display()))?;

		Out.push(Each);
	}

	Out.sort_by(|Left, Right| Left.ID.cmp(&Right.ID));

	let mut Seen:BTreeSet<String> = BTreeSet::new();

	for Each in &Out {
		if !Seen.insert(Each.ID.clone()) {
			return Err(format!("proposal id `{}` is declared twice", Each.ID));
		}
	}

	Ok(Out)
}

/// Read every proposal directory entry and return its reading.
pub fn Read_All(Root:&Path) -> Result<Vec<Reading>, String> {
	let mut Out:Vec<Reading> = Vec::new();

	for Each in Proposals(Root)? {
		Out.push(Fn(&Each, Root)?);
	}

	Ok(Out)
}

/// Classify the proposal into one promotion placement.
fn Classify(Proposal:&Proposal) -> String {
	let Kinds:BTreeSet<String> =
		Proposal.Nodes.iter().map(|Each| Each.Kind.to_lowercase()).collect();

	if Kinds.iter().any(|Each| {
		Each == "statemachine" || Each == "state" || Each == "transition"
	}) {
		return String::from("state-machine");
	}

	if Kinds.iter().any(|Each| {
		Each == "wiring"
			|| Each == "edge"
			|| Each == "graphnode"
			|| Each == "graphedge"
			|| Each == "invocation"
			|| Each == "binding"
			|| Each == "guard"
			|| Each == "capability"
	}) {
		return String::from("mlir-component");
	}

	if Kinds.iter().any(|Each| Each == "family" || Each == "storefamily") {
		return String::from("store-family");
	}

	if !Proposal.Dialects.is_empty() || !Proposal.Exports.is_empty() {
		return String::from("mlir-guard");
	}

	if Kinds.iter().any(|Each| Each == "element")
		|| Proposal
			.Nodes
			.iter()
			.any(|Each| Each.ID.starts_with("Land/Element/"))
	{
		return String::from("element");
	}

	if Kinds.iter().any(|Each| Each == "substrate")
		|| Proposal
			.Nodes
			.iter()
			.any(|Each| Each.ID.starts_with("Land/Substrate/"))
	{
		return String::from("substrate");
	}

	if Proposal.Nodes.is_empty() {
		return String::from("keep-local");
	}

	String::from("substrate")
}
