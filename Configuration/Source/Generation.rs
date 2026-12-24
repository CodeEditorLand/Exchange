//! # LibraryExchange::Generation: the derived cross-Element generation catalog
//!
//! ## Contract
//!
//! - `Fn(<Root>) -> Result<Model::Summary::Struct, String>`: reads
//!   `Element/Maintain/Model/Generation.json` as data, validates it against the
//!   Exchange assembly and custom-dialect scan and returns the derived
//!   generation catalog: owner rows with their scanned dialects, generator rows
//!   (`id`, `owner`, `producer`, `source`, `status`, `outputs`) and counts.
//! - `Json::Fn(<Summary>) -> String`: renders the deterministic pretty JSON
//!   written to `Element/Exchange/Configuration/Generated/Generation.json`.
//! - `Artifact::Write::Fn(<Root>, <Summary>) -> Result<PathBuf, String>`:
//!   writes that JSON through `Hosted::File::Write::Fn` and returns the path.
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
//!
//! Schema index: this file holds `Generation::Fn` and declares its children.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use crate::Generation::Artifact;
use crate::Generation::Ledger;
use crate::Generation::Model::Counts::Struct as Counts;
use crate::Generation::Model::Generator_Row::Struct as Generator_Row;
use crate::Generation::Model::Owner_Row::Struct as Owner_Row;
use crate::Generation::Model::Summary::Struct as Summary;
use crate::Generation::Support::Output_Ok;
use crate::Generation::Support::Scanned_Dialects;

pub mod Artifact;

pub mod Json;

pub mod Model;

mod Ledger;

mod Support;

/// Build the derived generation catalog from the Maintain registry and the
/// Exchange scan.
pub fn Fn(Root:&Path) -> Result<Summary, String> {
	let At = Artifact::Registry::Fn(Root);

	let Text = Hosted::File::Read::Fn(&At).map_err(|Error| {
		format!("generation registry {}: {Error}", At.display())
	})?;

	let Document =
		serde_json::from_str::<Ledger::Struct>(&Text).map_err(|Error| {
			format!("generation registry {}: {Error}", At.display())
		})?;

	if Document.Schema != "Land.Generation/1" {
		return Err(format!(
			"generation registry schema `{}` is not `Land.Generation/1`",
			Document.Schema
		));
	}

	let Dialects = Scanned_Dialects::Fn(Root)?;

	let mut Owners:BTreeMap<String, Ledger::Owner::Struct> = BTreeMap::new();

	for Owner in Document.Owners {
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

	let Overlaps:BTreeSet<String> = Document.Overlaps.into_iter().collect();

	let mut IDs:BTreeSet<String> = BTreeSet::new();

	let mut Seen_Outputs:BTreeMap<String, String> = BTreeMap::new();

	let mut Owner_Counts:BTreeMap<String, usize> = BTreeMap::new();

	let mut Counts = Counts::default();

	let mut Generators:Vec<Generator_Row> = Vec::new();

	for Row in Document.Generators {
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
			Output_Ok::Fn(Root, Output).map_err(|Why| {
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
