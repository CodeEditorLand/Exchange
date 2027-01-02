//! # LibraryExchange::Generation: the derived cross-Element generation catalog
//!
//! ## Contract
//!
//! - `Fn(<Root>) -> Result<Model::Summary::ModelSummaryRowType, String>`: reads
//!   the typed `Store::Derived::Kind::DerivedKindEnum::GenerationRegistry` rows
//!   published in `Target/Knowledge.redb` by Maintain, validates them against
//!   the Exchange assembly and custom-dialect scan and returns the derived
//!   generation catalog: owner rows with their scanned dialects, generator rows
//!   (`id`, `owner`, `producer`, `source`, `status`, `outputs`), the registry's
//!   allowlisted `Overlaps` paths and counts.
//! - `From_Rows(<Root>, <Rows>) -> Result<Model::Summary::ModelSummaryRowType,
//!   String>`: the same validation and projection over an explicit row vector,
//!   so tests need no store or JSON file.
//! - `MUST` derive every row and count from the published registry rows and the
//!   Exchange scan on each call; no generator row, owner root or count is
//!   hand-kept here.
//! - `MUST` refuse a duplicate owner or generator id, an owner whose root is
//!   not `Element/<Name>`, is missing or has no scanned assembly or custom
//!   dialect, a generator with an unknown owner, unknown status or source
//!   outside its owner root, and a malformed or duplicate output path that the
//!   registry `Overlaps` allowlist does not cover.
//! - `MUST NOT` import Maintain; the registry is read as typed derived rows.
//!
//! ## Limits
//!
//! - Reads only `Target/Knowledge.redb#DerivedGenerationRegistry`; missing or
//!   empty rows name `Maintain Build` as the publisher.
//! - No persistence: the typed summary is rebuilt in memory on every call and
//!   no JSON artifact is emitted; consumers read `Generation::Fn` directly.
//! - Outputs are validated structurally as Land-root-relative paths with an
//!   optional `#Section` suffix; the Maintain registry rows are the single
//!   owner of the output set, so Exchange keeps no parallel root allowlist.
//!   Existence is not required because several outputs are build-time artifacts
//!   under `Target/`.
//! - Findings, `SpliceAllow` and Maintain's discovery checks stay owned by
//!   Maintain; Exchange only projects and cross-checks the registry rows
//!   against its scan.
//! - Owner roots and generator sources are resolved through the canonical
//!   `Store::Derived::SourceInventory::File_Facts` path facts (`Exists` and
//!   `File_Exists`); the `Target/Knowledge.redb` artifact probe stays local
//!   because a derived store file is not a source fact.
//!
//! Schema index: this file holds `Generation::Fn` and declares its children.

pub mod Artifact;

pub mod Model;

mod Rows;

mod Support;

/// Build the derived generation catalog from the published generation-registry
/// rows and the Exchange scan.
pub fn Fn(Root: &Path) -> Result<Summary, String> {
	// Read the generation-registry rows once; the same verified rows feed both
	// the catalog projection and the stage input digest.
	let ((Outcome, Rows), Measured) = Hosted::Stage::Measure(|| {
		let At = Artifact::Store::Fn(Root);

		let Read = Read_Rows(&At);

		let Outcome = match &Read {
			Ok(Rows) => {
				match Rows.is_empty() {
					true => {
						Err(format!(
							"generation registry rows {} are empty; regenerate with \
					 `Maintain Build`",
							At.display()
						))
					},

					false => From_Rows(Root, Rows),
				}
			},

			Err(Why) => Err(Why.clone()),
		};

		(Outcome, Read.ok())
	});

	let Input_Digest = Rows
		.filter(|Rows| !Rows.is_empty())
		.map(|Rows| Hosted::Digest::Text::Fn(&format!("{:?}", Rows)));

	let Detail = match &Outcome {
		Ok(Summary) => {
			let mut Detail = Hosted::Stage::Detail::New(
				Hosted::Stage::Cache_Status::Uncached,
				Hosted::Stage::Why_Rebuilt::Always_Run,
			)
			.With_Output(Hosted::Digest::Text::Fn(&format!("{:?}", Summary)));

			if let Some(Digest) = Input_Digest {
				Detail = Detail.With_Input(Digest);
			}

			Detail
		},

		Err(_) => {
			let mut Detail = Hosted::Stage::Detail::New(
				Hosted::Stage::Cache_Status::Uncached,
				Hosted::Stage::Why_Rebuilt::Unknown,
			)
			.With_Success(false);

			if let Some(Digest) = Input_Digest {
				Detail = Detail.With_Input(Digest);
			}

			Detail
		},
	};

	let _ = Hosted::Stage::Emit(Hosted::Stage::Record::From(
		"Exchange.Generation",
		"Element/Exchange/Configuration/Source/Generation.rs",
		Measured,
		Detail,
	));

	Outcome
}

fn Read_Rows(
	At: &Path,
) -> Result<Vec<Store::Derived::Row::DerivedRowType>, String> {
	if !At.is_file() {
		return Err(format!(
			"generation registry rows {} are missing; regenerate with \
			 `Maintain Build`",
			At.display()
		));
	}

	Store::Derived::Read::Fn(
		At,
		Store::Derived::Kind::DerivedKindEnum::GenerationRegistry,
	)
	.map_err(|Error| {
		format!(
			"generation registry {}: {Error}; regenerate with `Maintain Build`",
			At.display()
		)
	})
}

/// Build the derived generation catalog from explicit published rows and the
/// Exchange scan.
pub fn From_Rows(
	Root: &Path,

	Rows: &[Store::Derived::Row::DerivedRowType],
) -> Result<Summary, String> {
	let Document = Rows::Decode(Rows);

	if Document.Schema != "Land.Generation/1" {
		return Err(format!(
			"generation registry schema `{}` is not `Land.Generation/1`",
			Document.Schema
		));
	}

	let Dialects = Scanned_Dialects::Fn(Root)?;

	let mut Owners: BBTreeMap<String, Rows::Owner> = BBTreeMap::new();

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

		if !Store::Derived::SourceInventory::File_Facts::Exists(Root, &Owner.Root) {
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

	let Overlaps: BBTreeSet<String> = Document.Overlaps.into_iter().collect();

	let mut IDs: BBTreeSet<String> = BBTreeSet::new();

	let mut Seen_Outputs: BBTreeMap<String, String> = BBTreeMap::new();

	let mut Owner_Counts: BBTreeMap<String, usize> = BBTreeMap::new();

	let mut Counts = Counts::default();

	let mut Generators: Vec<GeneratorRow> = Vec::new();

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

		if !Store::Derived::SourceInventory::File_Facts::File_Exists(Root, &Row.Source)
		{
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
			Output_Ok::Fn(Output).map_err(|Why| {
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

		Generators.push(GeneratorRow::From_Body(
			Row.ID.clone(),
			Generator_RowBody {
				ID: Row.ID,

				Owner: Row.Owner,

				Producer: Row.Producer,

				Source: Row.Source,

				Status: Row.Status,

				Outputs: Row.Outputs,
			},
		));
	}

	Generators.sort_by(|Left, Right| Left.Body.ID.cmp(&Right.Body.ID));

	let mut Owner_Rows: Vec<OwnerRow> = Vec::new();

	for (Name, Owner) in &Owners {
		let Owner_Dialects = Dialects.get(Name).cloned().unwrap_or_default();

		Counts.Dialects += Owner_Dialects.len();

		Owner_Rows.push(OwnerRow::From_Body(
			Name.clone(),
			Owner_RowBody {
				Name: Name.clone(),

				Root: Owner.Root.clone(),

				Provides: Owner.Provides.clone(),

				Dialects: Owner_Dialects,

				Generators: Owner_Counts.get(Name).copied().unwrap_or(0),
			},
		));
	}

	Counts.Owners = Owner_Rows.len();

	Counts.Generators = Generators.len();

	Ok(Summary::From_Body(
		String::from("Exchange.Generation"),
		SummaryBody {
			Counts,

			Owners: Owner_Rows,

			Generators,

			Overlaps: Overlaps.into_iter().collect(),
		},
	))
}

use std::path::Path;

use bbtree::unsync::{BBTreeMap, BBTreeSet};

use crate::Generation::{
	Model::{
		Counts::ModelCountsRowType as Counts,
		Generator_Row::{
			GeneratorRow,
			ModelGenerator_Row as Generator_RowBody,
		},
		Owner_Row::{ModelOwner_Row as Owner_RowBody, OwnerRow},
		Summary::{
			GenerationSummary as Summary,
			ModelSummaryRowType as SummaryBody,
		},
	},
	Support::{Output_Ok, Scanned_Dialects},
};
