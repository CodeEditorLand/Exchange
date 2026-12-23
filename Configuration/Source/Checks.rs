//! # LibraryExchange::Checks: test checks generated from the current codebase
//!
//! ## Contract
//!
//! - `Dialect_Compatibility(<Dialects>) -> Vec<Compatibility_Check>`: four
//!   checks per dialect - self, minor bump, patch bump and major bump - with
//!   `Expected` computed from the documented version rule, independent of
//!   `Dialect::Compatible_With`.
//! - `Export_Conformance(<Exports>) -> Vec<Conformance_Check>`: one check per
//!   export carrying its id, dialect and operation.
//! - `Coverage(<Dialects>, <Exports>) -> Result<(), String>`: every dialect has
//!   four compatibility checks and every export has a conformance check.
//!
//! ## Limits
//!
//! - Checks are generated in memory from scanned declarations; no test file is
//!   written and no store is opened.
//! - The expected compatibility values encode the version policy; changing the
//!   policy requires updating this oracle.

use Composite::{
	Atlas::Atlas as Model,
	Dialect::Dialect,
	Export::Export,
	Version::Version,
};

/// One generated compatibility check.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Compatibility_Check {
	/// The dialect the check came from.
	pub Dialect:String,

	/// The consumer's required version.
	pub Consumer:Version,

	/// The provider's offered version.
	pub Provider:Version,

	/// The independently computed expectation.
	pub Expected:bool,
}

/// One generated export-conformance check.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Conformance_Check {
	/// The export id.
	pub ID:String,

	/// The export dialect.
	pub Dialect:String,

	/// The export operation.
	pub Operation:String,
}

/// One generated atlas-node check.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Atlas_Check {
	/// The node id.
	pub ID:String,

	/// The node's parent, when any.
	pub Parent:Option<String>,

	/// The node's depth from a root.
	pub Depth:usize,
}

/// Generate four compatibility checks per dialect.
pub fn Dialect_Compatibility(Dialects:&[Dialect]) -> Vec<Compatibility_Check> {
	let mut Out:Vec<Compatibility_Check> = Vec::new();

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
			Out.push(Compatibility_Check {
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

/// Generate one conformance check per export.
pub fn Export_Conformance(Exports:&[Export]) -> Vec<Conformance_Check> {
	Exports
		.iter()
		.map(|Each| {
			Conformance_Check {
				ID:Each.ID.clone(),

				Dialect:Each.Dialect.clone(),

				Operation:Each.Operation.clone(),
			}
		})
		.collect()
}

/// Check that the generated checks cover every dialect and export.
pub fn Coverage(Dialects:&[Dialect], Exports:&[Export]) -> Result<(), String> {
	let Checks = Dialect_Compatibility(Dialects);

	if Checks.len() != Dialects.len() * 4 {
		return Err(format!(
			"compatibility checks: {} for {} dialects",
			Checks.len(),
			Dialects.len()
		));
	}

	for Each in Dialects {
		let Count =
			Checks.iter().filter(|Check| Check.Dialect == Each.Name).count();

		if Count != 4 {
			return Err(format!(
				"dialect `{}` has {Count} compatibility checks, expected 4",
				Each.Name
			));
		}
	}

	let Conformance = Export_Conformance(Exports);

	if Conformance.len() != Exports.len() {
		return Err(format!(
			"conformance checks: {} for {} exports",
			Conformance.len(),
			Exports.len()
		));
	}

	for Each in Exports {
		if !Conformance.iter().any(|Check| Check.ID == Each.ID) {
			return Err(format!(
				"export `{}` has no conformance check",
				Each.ID
			));
		}
	}

	Ok(())
}

/// Generate one check per atlas node.
pub fn Atlas_Checks(Atlas:&Model) -> Vec<Atlas_Check> {
	Atlas
		.Nodes
		.iter()
		.map(|Each| {
			Atlas_Check {
				ID:Each.ID.clone(),

				Parent:Each.Parent.clone(),

				Depth:Atlas.Depth(&Each.ID).unwrap_or(0),
			}
		})
		.collect()
}

/// Check that the atlas checks cover every node and every parent resolves.
pub fn Atlas_Coverage(Atlas:&Model) -> Result<(), String> {
	let Checks = Atlas_Checks(Atlas);

	if Checks.len() != Atlas.Count() {
		return Err(format!(
			"atlas checks: {} for {} nodes",
			Checks.len(),
			Atlas.Count()
		));
	}

	for Each in &Checks {
		if Atlas.Find(&Each.ID).is_none() {
			return Err(format!("atlas check `{}` has no node", Each.ID));
		}

		if let Some(Parent) = &Each.Parent {
			if Atlas.Find(Parent).is_none() {
				return Err(format!(
					"atlas check `{}` names missing parent `{Parent}`",
					Each.ID
				));
			}
		}

		if Each.Depth > Atlas.Count() {
			return Err(format!(
				"atlas check `{}` has impossible depth {}",
				Each.ID, Each.Depth
			));
		}
	}

	Ok(())
}
