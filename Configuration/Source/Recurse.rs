//! # LibraryExchange::Recurse: reverse-project a candidate into the codebase
//!
//! ## Contract
//!
//! - `Fn(<Candidate>, <Root>) -> Result<Report, String>`: compares the
//!   candidate's dialects, exports and Atlas nodes against the current dialect
//!   catalog, projected exports, Store families and Element manifests.
//! - The report classifies the placement target (`state-machine`,
//!   `mlir-component`, `store-family`, `mlir-guard`, `element`, `substrate` or
//!   `keep-local`), lists reused, overlapping, conflicting, new and unresolved
//!   artifacts, affected existing exports/nodes, and the number of generated
//!   cases.
//! - `MUST` reuse the existing descriptors, cases and semantic node builders;
//!   no second dialect, export, family or case definition lives here.
//!
//! ## Limits
//!
//! - Existing nodes are the Element manifests plus the Store family semantic
//!   nodes; the full file/declaration Atlas is not scanned.
//! - The report is in memory and has no lifecycle state or persistence yet.
//! - No mutation: a candidate never edits the codebase.

use std::{
	collections::{BTreeMap, BTreeSet},
	path::Path,
};

use Composite::{Atlas::Node, Candidate::Candidate, Seal};

/// One candidate's reverse-projection report.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Report {
	/// The candidate id.
	pub Candidate:String,

	/// The suggested promotion target.
	pub Target:String,

	/// Existing artifacts reused unchanged.
	pub Reuse:Vec<String>,

	/// Existing artifacts overlapped by a new candidate artifact.
	pub Overlaps:Vec<String>,

	/// Existing artifacts with the same key but a different definition.
	pub Conflicts:Vec<String>,

	/// Candidate artifacts not present in the current codebase.
	pub New:Vec<String>,

	/// Missing dialects, operations or required capabilities.
	pub Unresolved:Vec<String>,

	/// Existing exports/nodes affected by the candidate.
	pub Affected:Vec<String>,

	/// Number of cases the candidate would generate.
	pub Cases:usize,

	/// SHA-256 over the report text.
	pub Digest:String,
}

impl Report {
	/// The report's canonical text.
	pub fn Text(&self) -> String {
		let mut Lines:Vec<String> = vec![
			format!("Candidate|{}", self.Candidate),
			format!("Target|{}", self.Target),
			format!("Cases|{}", self.Cases),
		];

		for (Label, Values) in [
			("Reuse", &self.Reuse),
			("Overlap", &self.Overlaps),
			("Conflict", &self.Conflicts),
			("New", &self.New),
			("Unresolved", &self.Unresolved),
			("Affected", &self.Affected),
		] {
			for Each in Values {
				Lines.push(format!("{Label}|{Each}"));
			}
		}

		Lines.join("\n")
	}
}

/// Reverse-project one candidate against the current tree.
pub fn Fn(Candidate:&Candidate, Root:&Path) -> Result<Report, String> {
	Candidate.Check()?;

	let Declarations = crate::Scan::Fn(Root)?;

	let Existing_Dialects = crate::Dialects::All(&Declarations, Root)?;

	let Existing_Exports = crate::Project::Fn(&Declarations, Root)?;

	let Manifest_Nodes = crate::Atlas::Manifests(Root)?;

	let Store_Nodes = crate::Atlas::Store_Family_Nodes();

	let mut Existing_Nodes:BTreeMap<String, Node> = BTreeMap::new();

	for Each in Manifest_Nodes.into_iter().chain(Store_Nodes.into_iter()) {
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

	let Candidate_Dialects:BTreeSet<&str> =
		Candidate.Dialects.iter().map(|Each| Each.Name.as_str()).collect();

	let Provides:BTreeSet<&str> = Existing_Exports
		.iter()
		.flat_map(|Each| Each.Provides.iter().map(String::as_str))
		.chain(
			Candidate
				.Exports
				.iter()
				.flat_map(|Each| Each.Provides.iter().map(String::as_str)),
		)
		.collect();

	let mut Reuse:BTreeSet<String> = BTreeSet::new();

	let mut Overlaps:BTreeSet<String> = BTreeSet::new();

	let mut Conflicts:BTreeSet<String> = BTreeSet::new();

	let mut New:BTreeSet<String> = BTreeSet::new();

	let mut Unresolved:BTreeSet<String> = BTreeSet::new();

	let mut Affected:BTreeSet<String> = BTreeSet::new();

	for Each in &Candidate.Dialects {
		let Key = format!("dialect:{}", Each.Name);

		match Existing_Dialects.iter().find(|Other| Other.Name == Each.Name) {
			Some(Other) if Other == Each => {
				Reuse.insert(Key);
			},

			Some(_) => {
				Conflicts.insert(Key);
			},

			None => {
				New.insert(Key);
			},
		}
	}

	for Each in &Candidate.Exports {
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

					Affected.insert(Other.ID.clone());
				} else {
					New.insert(Key);
				}
			},
		}

		let Defined = Existing_Dialects
			.iter()
			.find(|Other| Other.Name == Each.Dialect)
			.or_else(|| {
				Candidate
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
				Affected.insert(Other.ID.clone());
			}
		}
	}

	for Each in &Candidate.Nodes {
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
			New.insert(Key);

			if let Some(Parent) = &Each.Parent {
				if Existing_Nodes.contains_key(Parent)
					|| Catalog_IDs.contains(Parent)
				{
					Affected.insert(Parent.clone());
				}
			}
		}

		for Other in Existing_Nodes.values() {
			if Other.Parent.as_deref() == Some(Each.ID.as_str()) {
				Affected.insert(Other.ID.clone());
			}
		}
	}

	let Cases = crate::Cases::Dialect_Compatibility(&Candidate.Dialects).len()
		+ crate::Cases::Export_Conformance(&Candidate.Exports).len()
		+ Candidate.Nodes.len();

	let mut Report = Report {
		Candidate:Candidate.ID.clone(),

		Target:Target(Candidate),

		Reuse:Reuse.into_iter().collect(),

		Overlaps:Overlaps.into_iter().collect(),

		Conflicts:Conflicts.into_iter().collect(),

		New:New.into_iter().collect(),

		Unresolved:Unresolved.into_iter().collect(),

		Affected:Affected.into_iter().collect(),

		Cases,

		Digest:String::new(),
	};

	Report.Digest = Seal::Digest_Of(&Report.Text());

	Ok(Report)
}

/// Classify the candidate into one promotion target.
fn Target(Candidate:&Candidate) -> String {
	let Kinds:BTreeSet<String> =
		Candidate.Nodes.iter().map(|Each| Each.Kind.to_lowercase()).collect();

	if Kinds.iter().any(|Each| {
		Each == "statemachine" || Each == "state" || Each == "transition"
	}) {
		return String::from("state-machine");
	}

	if Kinds.iter().any(|Each| {
		Each == "wiring"
			|| Each == "edge"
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

	if !Candidate.Dialects.is_empty() || !Candidate.Exports.is_empty() {
		return String::from("mlir-guard");
	}

	if Kinds.iter().any(|Each| Each == "element")
		|| Candidate
			.Nodes
			.iter()
			.any(|Each| Each.ID.starts_with("Land/Element/"))
	{
		return String::from("element");
	}

	if Kinds.iter().any(|Each| Each == "substrate")
		|| Candidate
			.Nodes
			.iter()
			.any(|Each| Each.ID.starts_with("Land/Substrate/"))
	{
		return String::from("substrate");
	}

	if Candidate.Nodes.is_empty() {
		return String::from("keep-local");
	}

	String::from("substrate")
}
