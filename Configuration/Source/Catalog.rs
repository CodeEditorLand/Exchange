//! # LibraryExchange::Catalog: the Exchange catalog summary
//!
//! ## Contract
//!
//! - `Fn(<Root>) -> Result<Model::Summary::Struct, String>`: scans every
//!   Element assembly and custom dialect, projects the exports, resolves
//!   requirements and returns the catalog summary: pinned counts, per-Element
//!   capability/material rows, custom `EXPORTS` payloads and the unresolved
//!   keys.
//! - `Json::Fn(<Summary>) -> String`: renders the deterministic pretty JSON
//!   written to `Element/Exchange/Configuration/Generated/Catalog.json`.
//! - `Write::Fn(<Root>, <Summary>) -> Result<PathBuf, String>`: writes that
//!   JSON through `Hosted::File::Write::Fn` and returns the path.
//! - `MUST` derive every row from the scanned declarations, projected exports
//!   and dialect catalog on each call; no row or count is hand-kept here.
//! - `MUST` classify an unresolved requirement edge as assembly when the
//!   requiring export belongs to an assembly dialect, and as custom otherwise.
//!
//! ## Limits
//!
//! - Counts are pinned by `Test/Exchange.rs`; adding an assembly, material,
//!   capability, dialect operation or requirement edge changes the summary and
//!   the test must be updated with the generator.
//! - JSON is rendered from the typed serde rows through `serde_json`: sorted
//!   rows, forward-slash relative source paths, two-space indentation, inline
//!   scalar arrays and inline flat row objects, deterministic bytes.
//! - Material and payload rows reuse the `Declare` owner rows
//!   (`Declare::Contract::Material::Struct`,
//!   `Declare::Contract::Payload::Struct`); `Model::Capability_Row::Struct`,
//!   `Model::Element_Row::Struct`, `Model::Custom_Row::Struct`,
//!   `Model::Counts::Struct` and `Model::Summary::Struct` are the catalog's own
//!   typed rows.
//! - `Layout::Render::Fn`, `Layout::Inline_Strings::Fn` and
//!   `Layout::Inline_Rows::Fn` are the one JSON layout implementation shared
//!   with `Generation::Json::Fn`; the generation catalog does not carry a
//!   second formatter.
//! - No persistence: the summary is rebuilt on every call; `Write::Fn`
//!   refreshes the checked-in file when it differs.
//!
//! Schema index: this file holds `Catalog::Fn` and declares its children.

use std::collections::BTreeSet;
use std::path::Path;

use crate::Catalog::Model::Capability_Row::Struct as Capability_Row;
use crate::Catalog::Model::Counts::Struct as Counts;
use crate::Catalog::Model::Custom_Row::Struct as Custom_Row;
use crate::Catalog::Model::Element_Row::Struct as Element_Row;
use crate::Catalog::Model::Summary::Struct as Summary;
use crate::Catalog::Relative;

pub(crate) mod Layout;

pub mod Json;

pub mod Model;

pub mod Generated;

pub mod Write;

mod Relative;

/// Build the catalog summary from source.
pub fn Fn(Root:&Path) -> Result<Summary, String> {
	let Declarations = crate::Scan::Fn(Root)?;

	let Projected = crate::Project::Fn(&Declarations, Root)?;

	let Dialects = crate::Dialects::All::Fn(&Declarations, Root)?;

	let Custom = crate::Dialects::Custom::Fn(Root)?;

	let Resolution = crate::Resolve::Fn(&Projected);

	let Assembly_Dialects:BTreeSet<String> = crate::Dialects::Fn(&Declarations)
		.into_iter()
		.map(|Each| Each.Name)
		.collect();

	let Capabilities =
		Projected.iter().filter(|Each| Each.Operation == "capability").count();

	let Materials =
		Projected.iter().filter(|Each| Each.Operation == "material").count();

	let Assembly_Exports = Capabilities + Materials;

	let Custom_Operations = Projected
		.iter()
		.filter(|Each| !Assembly_Dialects.contains(&Each.Dialect))
		.count();

	let mut Unresolved_Assembly = 0;

	let mut Unresolved_Custom = 0;

	for (Requirer, _) in &Resolution.Unresolved {
		let Assembly = Projected
			.iter()
			.find(|Each| &Each.ID == Requirer)
			.map(|Each| Assembly_Dialects.contains(&Each.Dialect))
			.unwrap_or(false);

		if Assembly {
			Unresolved_Assembly += 1;
		} else {
			Unresolved_Custom += 1;
		}
	}

	let Elements:Vec<Element_Row> = Declarations
		.iter()
		.map(|Each| {
			Element_Row {
				Element:Each.Element.clone(),

				Dialect:crate::Dialects::Name::Fn(&Each.Element),

				Source:Relative::Fn(&Each.Source, Root),

				Requires:Each.Requires.clone(),

				Capabilities:Each
					.Provides
					.iter()
					.map(|Key| {
						Capability_Row {
							Key:Key.clone(),

							Requires:Each.Requires.clone(),
						}
					})
					.collect(),

				Materials:Each.Materials.clone(),
			}
		})
		.collect();

	let Custom_Rows:Vec<Custom_Row> = Custom
		.iter()
		.map(|Each| {
			Custom_Row {
				Owner:Each.Owner.clone(),

				Dialect:Each.Dialect.Name.clone(),

				Version:Each.Dialect.Version.clone(),

				Source:Relative::Fn(&Each.Source, Root),

				Operations:Each.Dialect.Operations.clone(),

				Exports:Each
					.Dialect
					.Operations
					.iter()
					.map(|Operation| {
						let Found = Projected.iter().find(|One| {
							One.Dialect == Each.Dialect.Name
								&& &One.Operation == Operation
						});

						crate::Declare::Contract::Payload::Struct {
							Operation:Operation.clone(),

							Inputs:Found
								.map(|One| One.Inputs.clone())
								.unwrap_or_default(),

							Outputs:Found
								.map(|One| One.Outputs.clone())
								.unwrap_or_default(),

							Requires:Found
								.map(|One| One.Requires.clone())
								.unwrap_or_default(),

							Provides:Found
								.map(|One| One.Provides.clone())
								.unwrap_or_default(),
						}
					})
					.collect(),
			}
		})
		.collect();

	Ok(Summary {
		Counts:Counts {
			Assemblies:Declarations.len(),

			Dialects:Dialects.len(),

			Capabilities,

			Materials,

			Assembly_Exports,

			Custom_Dialects:Custom.len(),

			Custom_Operations,

			Exports:Projected.len(),

			Unresolved:Resolution.Unresolved.len(),

			Unresolved_Assembly,

			Unresolved_Custom,
		},

		Unresolved_Keys:Resolution.Unresolved_Keys(),

		Elements,

		Custom:Custom_Rows,
	})
}
