//! # LibraryExchange::Generation: the derived cross-Element generation catalog
//!
//! ## Contract
//!
//! - `Fn(<Root>) -> Result<Summary, String>`: reads
//!   `Element/Maintain/Model/Generation.json` as data, validates it against the
//!   Exchange assembly and custom-dialect scan and returns the derived
//!   generation catalog: owner rows with their scanned dialects, generator rows
//!   (`id`, `owner`, `producer`, `source`, `status`, `outputs`) and counts.
//! - `Json(<Summary>) -> String`: renders the deterministic pretty JSON written
//!   to `Element/Exchange/Configuration/Generated/Generation.json`.
//! - `Write(<Root>, <Summary>) -> Result<PathBuf, String>`: writes that JSON
//!   through `Hosted::File::Write::Fn` and returns the path.
//! - `MUST` derive every row and count from the Maintain registry and the
//!   Exchange scan on each call; no generator row, owner root or count is
//!   hand-kept here.
//! - `MUST` refuse a duplicate owner or generator id, an owner whose root is
//!   not `Element/<Name>`, is missing or has no scanned assembly or custom
//!   dialect, a generator with an unknown owner, unknown status or source
//!   outside its owner root, and a malformed or duplicate output path that the
//!   registry `Overlaps` allowlist does not cover.
//! - `MUST NOT` import Maintain; the registry is read as JSON data.
//!
//! ## Limits
//!
//! - Reads only the standard `Element/Maintain/Model/Generation.json` path.
//! - Outputs are validated as Land-root-relative paths under a known
//!   `Element/<Element>` tree or `Target/`, with an optional `#Section` suffix;
//!   existence is not required because several outputs are build-time artifacts
//!   under `Target/`.
//! - Findings, `SpliceAllow` and Maintain's discovery checks stay owned by
//!   Maintain; Exchange only projects and cross-checks the registry rows
//!   against its scan.

use std::{
	collections::{BTreeMap, BTreeSet},
	path::{Path, PathBuf},
};

use serde::{Deserialize, Serialize};

/// One generation owner row derived from the registry and the Exchange scan.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Owner_Row {
	/// Owner name (`Maintain`, `Water`, `Exchange`, `Common`).
	pub Name:String,

	/// Owner root relative to the Land root (`Element/<Name>`).
	pub Root:String,

	/// Capabilities the owner provides.
	#[serde(serialize_with = "crate::Catalog::Inline_Strings")]
	pub Provides:Vec<String>,

	/// Dialects Exchange scans for this owner, sorted.
	#[serde(serialize_with = "crate::Catalog::Inline_Strings")]
	pub Dialects:Vec<String>,

	/// Number of registry generator rows this owner declares.
	pub Generators:usize,
}

/// One generator row projected from the Maintain generation registry.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Generator_Row {
	/// Stable generator id (`<Owner>.<Surface>.<Name>`).
	#[serde(rename = "id")]
	pub ID:String,

	/// Owning owner name.
	pub Owner:String,

	/// Provenance producer stamped on the generated output.
	pub Producer:String,

	/// Generator source relative to the Land root.
	pub Source:String,

	/// Migration status: `Registered`, `Migrated`, `Legacy` or `Retired`.
	pub Status:String,

	/// Generated outputs: a Land-root-relative path or a `path#Section` slice.
	#[serde(serialize_with = "crate::Catalog::Inline_Strings")]
	pub Outputs:Vec<String>,
}

/// The derived generation catalog counts.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Counts {
	/// Registry owner rows.
	pub Owners:usize,

	/// Registry generator rows.
	pub Generators:usize,

	/// Output entries across every generator row.
	pub Outputs:usize,

	/// Generators in `Registered` status.
	pub Registered:usize,

	/// Generators in `Migrated` status.
	pub Migrated:usize,

	/// Generators in `Legacy` status.
	pub Legacy:usize,

	/// Generators in `Retired` status.
	pub Retired:usize,

	/// Exchange dialects owned by the registry owners.
	pub Dialects:usize,
}

/// The derived generation catalog summary.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Summary {
	/// The derived counts.
	pub Counts:Counts,

	/// One row per registry owner, sorted by owner name.
	pub Owners:Vec<Owner_Row>,

	/// One row per registry generator, sorted by generator id.
	pub Generators:Vec<Generator_Row>,
}

/// The Maintain generation registry document, read as data.
#[derive(Deserialize)]
struct Ledger {
	/// Ledger schema (`Land.Generation/1`).
	Schema:String,

	/// The owner rows.
	Owners:Vec<Ledger_Owner>,

	/// The generator rows.
	Generators:Vec<Ledger_Row>,

	/// Output paths whose duplicate producer is allowlisted.
	#[serde(default)]
	Overlaps:Vec<String>,
}

/// One owner row of the Maintain generation registry.
#[derive(Deserialize)]
struct Ledger_Owner {
	/// Owner name.
	Name:String,

	/// Owner root relative to the Land root.
	Root:String,

	/// Capabilities the owner provides.
	Provides:Vec<String>,
}

/// One generator row of the Maintain generation registry.
#[derive(Deserialize)]
struct Ledger_Row {
	/// Stable generator id.
	ID:String,

	/// Owning owner name.
	Owner:String,

	/// Provenance producer.
	Producer:String,

	/// Generator source relative to the Land root.
	Source:String,

	/// Migration status.
	Status:String,

	/// Generated outputs.
	Outputs:Vec<String>,
}

/// The Maintain generation registry path under a Land root.
pub fn Registry(Root:&Path) -> PathBuf {
	Root.join("Element").join("Maintain").join("Model").join("Generation.json")
}

/// The derived generation catalog path under a Land root.
pub fn Generated(Root:&Path) -> PathBuf {
	Root.join("Element")
		.join("Exchange")
		.join("Configuration")
		.join("Generated")
		.join("Generation.json")
}

/// The dialects Exchange scans for each Element, keyed by Element name.
fn Scanned_Dialects(
	Root:&Path,
) -> Result<BTreeMap<String, Vec<String>>, String> {
	let Declarations = crate::Scan::Fn(Root)?;

	let Custom = crate::Dialects::Custom(Root)?;

	let mut Out:BTreeMap<String, Vec<String>> = BTreeMap::new();

	for Each in &Declarations {
		Out.entry(Each.Element.clone())
			.or_default()
			.push(crate::Dialects::Name(&Each.Element));
	}

	for Each in &Custom {
		Out.entry(Each.Owner.clone())
			.or_default()
			.push(Each.Dialect.Name.clone());
	}

	for Dialects in Out.values_mut() {
		Dialects.sort();

		Dialects.dedup();
	}

	Ok(Out)
}

/// Whether `Output` is a Land-root-relative generated output under a known
/// Element tree or `Target/`, with an optional `#Section` suffix.
fn Output_Ok(Root:&Path, Output:&str) -> Result<(), String> {
	let (Path, Section) = match Output.split_once('#') {
		Some((Path, Section)) => (Path, Some(Section)),

		None => (Output, None),
	};

	if let Some(Section) = Section {
		if Section.is_empty() || Section.contains('/') || Section.contains('#')
		{
			return Err(format!("`{Output}` has a malformed section"));
		}
	}

	if Path.is_empty() || Path.starts_with('/') || Path.contains('\\') {
		return Err(format!(
			"`{Output}` is not a Land-root-relative output path"
		));
	}

	let Segments:Vec<&str> = Path.split('/').collect();

	if Segments
		.iter()
		.any(|Each| Each.is_empty() || *Each == "." || *Each == "..")
	{
		return Err(format!("`{Output}` has an empty or parent segment"));
	}

	if Segments[0] == "Target" {
		return match Segments.len() >= 2 {
			true => Ok(()),

			false => Err(format!("`{Output}` is not a `Target/` output path")),
		};
	}

	if Segments[0] == "Element" && Segments.len() >= 3 {
		return match Root.join("Element").join(Segments[1]).is_dir() {
			true => Ok(()),

			false => {
				Err(format!(
					"`{Output}` names unknown Element `{}`",
					Segments[1]
				))
			},
		};
	}

	Err(format!("`{Output}` is not under `Element/<Element>/` or `Target/`"))
}

/// Build the derived generation catalog from the Maintain registry and the
/// Exchange scan.
pub fn Fn(Root:&Path) -> Result<Summary, String> {
	let At = Registry(Root);

	let Text = Hosted::File::Read::Fn(&At).map_err(|Error| {
		format!("generation registry {}: {Error}", At.display())
	})?;

	let Ledger = serde_json::from_str::<Ledger>(&Text).map_err(|Error| {
		format!("generation registry {}: {Error}", At.display())
	})?;

	if Ledger.Schema != "Land.Generation/1" {
		return Err(format!(
			"generation registry schema `{}` is not `Land.Generation/1`",
			Ledger.Schema
		));
	}

	let Dialects = Scanned_Dialects(Root)?;

	let mut Owners:BTreeMap<String, Ledger_Owner> = BTreeMap::new();

	for Owner in Ledger.Owners {
		let Name = Owner.Name.clone();

		if Name.is_empty() {
			return Err(String::from("generation owner has an empty Name"));
		}

		let Expected = format!("Element/{Name}");

		if Owner.Root != Expected {
			return Err(format!(
				"generation owner `{Name}` root `{}` does not match `{Expected}`",
				Owner.Root
			));
		}

		if !Root.join(&Owner.Root).is_dir() {
			return Err(format!(
				"generation owner `{Name}` root `{}` is missing",
				Owner.Root
			));
		}

		if Owner.Provides.is_empty() {
			return Err(format!("generation owner `{Name}` provides nothing"));
		}

		if !Dialects.contains_key(&Name) {
			return Err(format!(
				"generation owner `{Name}` has no Exchange assembly or custom \
				 dialect under `{}`",
				Owner.Root
			));
		}

		if Owners.insert(Name.clone(), Owner).is_some() {
			return Err(format!("generation owner `{Name}` is declared twice"));
		}
	}

	let Overlaps:BTreeSet<String> = Ledger.Overlaps.into_iter().collect();

	let mut IDs:BTreeSet<String> = BTreeSet::new();

	let mut Seen_Outputs:BTreeMap<String, String> = BTreeMap::new();

	let mut Owner_Counts:BTreeMap<String, usize> = BTreeMap::new();

	let mut Counts = Counts::default();

	let mut Generators:Vec<Generator_Row> = Vec::new();

	for Row in Ledger.Generators {
		for (Field, Value) in [
			("ID", &Row.ID),
			("Owner", &Row.Owner),
			("Producer", &Row.Producer),
			("Source", &Row.Source),
			("Status", &Row.Status),
		] {
			if Value.is_empty() {
				return Err(format!(
					"generation row `{}` has an empty {Field}",
					Row.ID
				));
			}
		}

		if !IDs.insert(Row.ID.clone()) {
			return Err(format!(
				"generation row `{}` is declared twice",
				Row.ID
			));
		}

		let Some(Owner) = Owners.get(&Row.Owner) else {
			return Err(format!(
				"generation row `{}` names unknown owner `{}`",
				Row.ID, Row.Owner
			));
		};

		if !matches!(
			Row.Status.as_str(),
			"Registered" | "Migrated" | "Legacy" | "Retired"
		) {
			return Err(format!(
				"generation row `{}` has unknown Status `{}`",
				Row.ID, Row.Status
			));
		}

		if !Root.join(&Row.Source).is_file() {
			return Err(format!(
				"generation row `{}` source `{}` is missing",
				Row.ID, Row.Source
			));
		}

		if !Row.Source.starts_with(&format!("{}/", Owner.Root)) {
			return Err(format!(
				"generation row `{}` source `{}` is outside owner root `{}`",
				Row.ID, Row.Source, Owner.Root
			));
		}

		for Output in &Row.Outputs {
			Output_Ok(Root, Output).map_err(|Why| {
				format!("generation row `{}` output {Why}", Row.ID)
			})?;

			if Row.Status == "Retired" {
				continue;
			}

			if let Some(Previous) =
				Seen_Outputs.insert(Output.clone(), Row.ID.clone())
			{
				if !Overlaps.contains(Output) {
					return Err(format!(
						"generation output `{Output}` has two producers: \
						 `{Previous}` and `{}`",
						Row.ID
					));
				}
			}
		}

		match Row.Status.as_str() {
			"Registered" => Counts.Registered += 1,

			"Migrated" => Counts.Migrated += 1,

			"Legacy" => Counts.Legacy += 1,

			"Retired" => Counts.Retired += 1,

			_ => {},
		}

		Counts.Outputs += Row.Outputs.len();

		*Owner_Counts.entry(Row.Owner.clone()).or_default() += 1;

		Generators.push(Generator_Row {
			ID:Row.ID,

			Owner:Row.Owner,

			Producer:Row.Producer,

			Source:Row.Source,

			Status:Row.Status,

			Outputs:Row.Outputs,
		});
	}

	Generators.sort_by(|Left, Right| Left.ID.cmp(&Right.ID));

	let mut Owner_Rows:Vec<Owner_Row> = Vec::new();

	for (Name, Owner) in &Owners {
		let Owner_Dialects = Dialects.get(Name).cloned().unwrap_or_default();

		Counts.Dialects += Owner_Dialects.len();

		Owner_Rows.push(Owner_Row {
			Name:Name.clone(),

			Root:Owner.Root.clone(),

			Provides:Owner.Provides.clone(),

			Dialects:Owner_Dialects,

			Generators:Owner_Counts.get(Name).copied().unwrap_or(0),
		});
	}

	Counts.Owners = Owner_Rows.len();

	Counts.Generators = Generators.len();

	Ok(Summary { Counts, Owners:Owner_Rows, Generators })
}

/// Render the deterministic derived generation catalog JSON.
pub fn Json(Summary:&Summary) -> String {
	let Document = Generation_Document {
		schema:"Exchange/Generation",

		version:"1",

		counts:&Summary.Counts,

		owners:&Summary.Owners,

		generators:&Summary.Generators,
	};

	crate::Catalog::Render(&Document)
}

/// The generation document with the checked-in `Generation.json` field order.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Generation_Document<'a> {
	schema:&'static str,

	version:&'static str,

	counts:&'a Counts,

	#[serde(serialize_with = "crate::Catalog::Inline_Rows")]
	owners:&'a [Owner_Row],

	#[serde(serialize_with = "crate::Catalog::Inline_Rows")]
	generators:&'a [Generator_Row],
}

/// Write the derived generation catalog JSON under the Land root.
pub fn Write(Root:&Path, Summary:&Summary) -> Result<PathBuf, String> {
	let At = Generated(Root);

	Hosted::File::Write::Fn(&At, &Json(Summary))?;

	Ok(At)
}
