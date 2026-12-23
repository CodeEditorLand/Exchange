//! # LibraryExchange::Cases: test cases generated from the current codebase
//!
//! ## Contract
//!
//! - `Dialect_Compatibility(<Dialects>) -> Vec<Compatibility_Case>`: four cases
//!   per dialect - self, minor bump, patch bump and major bump - with
//!   `Expected` computed from the documented version rule, independent of
//!   `Dialect::Compatible_With`.
//! - `Export_Conformance(<Exports>) -> Vec<Conformance_Case>`: one case per
//!   export carrying its id, dialect and operation.
//! - `Coverage(<Dialects>, <Exports>) -> Result<(), String>`: every dialect has
//!   four compatibility cases and every export has a conformance case.
//!
//! ## Limits
//!
//! - Cases are generated in memory from scanned declarations; no test file is
//!   written and no store is opened.
//! - The expected compatibility values encode the version policy; changing the
//!   policy requires updating this oracle.

use Composite::{
	Atlas::Atlas as Model,
	Dialect::Dialect,
	Export::Export,
	Version::Version,
};

/// One generated compatibility case.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Compatibility_Case {
	/// The dialect the case came from.
	pub Dialect:String,

	/// The consumer's required version.
	pub Consumer:Version,

	/// The provider's offered version.
	pub Provider:Version,

	/// The independently computed expectation.
	pub Expected:bool,
}

/// One generated export-conformance case.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Conformance_Case {
	/// The export id.
	pub ID:String,

	/// The export dialect.
	pub Dialect:String,

	/// The export operation.
	pub Operation:String,
}

/// One generated atlas-node case.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Atlas_Case {
	/// The node id.
	pub ID:String,

	/// The node's parent, when any.
	pub Parent:Option<String>,

	/// The node's depth from a root.
	pub Depth:usize,
}

/// Generate four compatibility cases per dialect.
pub fn Dialect_Compatibility(Dialects:&[Dialect]) -> Vec<Compatibility_Case> {
	let mut Out:Vec<Compatibility_Case> = Vec::new();

	for Each in Dialects {
		let Some(Consumer) = Version::Parse(&Each.Version) else {
			continue;
		};

		let Minor = Version::New(
			Consumer.Major,
			Consumer.Minor.saturating_add(1),
			None,
		);

		let Patch = Version::New(
			Consumer.Major,
			Consumer.Minor,
			Some(Consumer.Patch.unwrap_or(0).saturating_add(1)),
		);

		let Major = Version::New(Consumer.Major.saturating_add(1), 0, None);

		for Provider in [Consumer.clone(), Minor, Patch, Major] {
			Out.push(Compatibility_Case {
				Dialect:Each.Name.clone(),

				Expected:Expected(&Consumer, &Provider),

				Consumer:Consumer.clone(),

				Provider,
			});
		}
	}

	Out
}

/// The documented compatibility rule, used as the test oracle.
fn Expected(Consumer:&Version, Provider:&Version) -> bool {
	if Consumer.Major != Provider.Major {
		return false;
	}

	if Consumer.Minor != Provider.Minor {
		return Consumer.Minor < Provider.Minor;
	}

	Consumer.Patch.unwrap_or(0) <= Provider.Patch.unwrap_or(0)
}

/// Generate one conformance case per export.
pub fn Export_Conformance(Exports:&[Export]) -> Vec<Conformance_Case> {
	Exports
		.iter()
		.map(|Each| {
			Conformance_Case {
				ID:Each.ID.clone(),

				Dialect:Each.Dialect.clone(),

				Operation:Each.Operation.clone(),
			}
		})
		.collect()
}

/// Check that the generated cases cover every dialect and export.
pub fn Coverage(Dialects:&[Dialect], Exports:&[Export]) -> Result<(), String> {
	let Cases = Dialect_Compatibility(Dialects);

	if Cases.len() != Dialects.len() * 4 {
		return Err(format!(
			"compatibility cases: {} for {} dialects",
			Cases.len(),
			Dialects.len()
		));
	}

	for Each in Dialects {
		let Count =
			Cases.iter().filter(|Case| Case.Dialect == Each.Name).count();

		if Count != 4 {
			return Err(format!(
				"dialect `{}` has {Count} compatibility cases, expected 4",
				Each.Name
			));
		}
	}

	let Conformance = Export_Conformance(Exports);

	if Conformance.len() != Exports.len() {
		return Err(format!(
			"conformance cases: {} for {} exports",
			Conformance.len(),
			Exports.len()
		));
	}

	for Each in Exports {
		if !Conformance.iter().any(|Case| Case.ID == Each.ID) {
			return Err(format!(
				"export `{}` has no conformance case",
				Each.ID
			));
		}
	}

	Ok(())
}

/// Generate one case per atlas node.
pub fn Atlas_Cases(Atlas:&Model) -> Vec<Atlas_Case> {
	Atlas
		.Nodes
		.iter()
		.map(|Each| {
			Atlas_Case {
				ID:Each.ID.clone(),

				Parent:Each.Parent.clone(),

				Depth:Atlas.Depth(&Each.ID).unwrap_or(0),
			}
		})
		.collect()
}

/// Check that the atlas cases cover every node and every parent resolves.
pub fn Atlas_Coverage(Atlas:&Model) -> Result<(), String> {
	let Cases = Atlas_Cases(Atlas);

	if Cases.len() != Atlas.Count() {
		return Err(format!(
			"atlas cases: {} for {} nodes",
			Cases.len(),
			Atlas.Count()
		));
	}

	for Each in &Cases {
		if Atlas.Find(&Each.ID).is_none() {
			return Err(format!("atlas case `{}` has no node", Each.ID));
		}

		if let Some(Parent) = &Each.Parent {
			if Atlas.Find(Parent).is_none() {
				return Err(format!(
					"atlas case `{}` names missing parent `{Parent}`",
					Each.ID
				));
			}
		}

		if Each.Depth > Atlas.Count() {
			return Err(format!(
				"atlas case `{}` has impossible depth {}",
				Each.ID, Each.Depth
			));
		}
	}

	Ok(())
}
