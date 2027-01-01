//! # LibraryExchange::Catalog: the Exchange catalog summary
//!
//! ## Contract
//!
//! - `Fn(<Root>) -> Result<Model::Summary::ModelSummaryRowType, String>`: scans every
//!   Element assembly and custom dialect, projects the exports, resolves
//!   requirements and returns the catalog summary: derived counts, per-Element
//!   capability/material rows, custom `EXPORTS` payloads and the unresolved
//!   keys.
//! - `MUST` derive every row from the scanned declarations, projected exports
//!   and dialect catalog on each call; no row or count is hand-kept here.
//! - `MUST` classify an unresolved requirement edge as assembly when the
//!   requiring export belongs to an assembly dialect, and as custom otherwise.
//!
//! ## Limits
//!
//! - Counts are derived from the rows on each call; the tests assert the row
//!   shape and resolved rows rather than pinning aggregate counts. Adding an
//!   assembly, material, capability, dialect operation or requirement edge
//!   changes the summary rows.
//! - Material and payload rows reuse the `Declare` owner rows
//!   (`Declare::Contract::Material::ContractMaterial`,
//!   `Declare::Contract::Payload::ContractPayload`); `Model::Capability_Row::ModelCapability_Row`,
//!   `Model::Element_Row::ModelElement_Row`, `Model::Custom_Row::ModelCustom_Row`,
//!   `Model::Counts::ModelCountsRowType` and `Model::Summary::ModelSummaryRowType` are the catalog's own
//!   typed rows.
//! - No persistence: the typed summary is rebuilt in memory on every call and
//!   no JSON artifact is emitted; consumers read `Catalog::Fn` directly.
//!
//! Schema index: this file holds `Catalog::Fn` and declares its children.

pub mod Model;

mod Relative;

/// Build the catalog summary from source.
pub fn Fn(Root: &Path) -> Result<Summary, String> {

	let Declarations = crate::Scan::Fn(Root)?;

	let Projected = crate::Project::Fn(&Declarations, Root)?;

	let Dialects = crate::Dialects::All::Fn(&Declarations, Root)?;

	let Custom = crate::Dialects::Custom::Fn(Root)?;

	let Resolution = crate::Resolve::Fn(&Projected);

	let Assembly_Dialects: BBTreeSet<String> =
		crate::Dialects::Fn(&Declarations)
			.into_iter()
			.map(|Each| Each.Name)
			.collect();

	let Capabilities =
		Projected
			.iter()
			.filter(|Each| {
				Each.Operation == Operation::Enum::Capability.As_Str()
			})
			.count();

	let Materials =
		Projected
			.iter()
			.filter(|Each| {
				Each.Operation == Operation::Enum::Material.As_Str()
			})
			.count();

	let Assembly_Exports = Capabilities + Materials;

	let Custom_Operations = Projected
		.iter()
		.filter(|Each| !Assembly_Dialects.contains(&Each.Dialect))
		.count();

	let mut Unresolved_Assembly = 0;

	let mut Unresolved_Custom = 0;

	for (Requirer, _) in &Resolution.Body.Unresolved {
		if Projected
			.iter()
			.find(|Each| &Each.ID == Requirer)
			.map(|Each| Assembly_Dialects.contains(&Each.Dialect))
			.unwrap_or(false)

		{
			Unresolved_Assembly += 1;
		} else {
			Unresolved_Custom += 1;
		}
	}

	let Elements: Vec<ElementRow> = Declarations
		.iter()
		.map(|Each| {
			ElementRow::From_Body(
				Each.Body.Element.clone(),

				Element_RowBody {
					Element: Each.Body.Element.clone(),

					Dialect: crate::Dialects::Name::Fn(&Each.Body.Element),

					Source: Relative::Fn(&Each.Body.Source, Root),

					Requires: Each.Body.Requires.clone(),

					Capabilities: Each
						.Body
						.Provides
						.iter()
						.map(|Key| {
							CapabilityRow::From_Body(
								Key.clone(),

								Capability_RowBody {
									Key: Key.clone(),

									Requires: Each.Body.Requires.clone(),
								},
							)
						})
						.collect(),

					Materials: Each.Body.Materials.clone(),
				},
			)
		})
		.collect();

	let Custom_Rows:Vec<CustomRow> = Custom
		.iter()
		.map(|Each| {
			CustomRow::From_Body(format!("{}.{}", Each.Body.Owner, Each.Body.Dialect.Name), Custom_RowBody {
				Owner:Each.Body.Owner.clone(),

				Dialect:Each.Body.Dialect.Name.clone(),

				Version:Each.Body.Dialect.Version.clone(),

				Source:Relative::Fn(&Each.Body.Source, Root),

				Operations:Each.Body.Dialect.Operations.clone(),

				Exports:Each
					.Body
					.Dialect
					.Operations
					.iter()
					.map(|Operation| {
						let Found = Projected.iter().find(|One| {
							One.Dialect == Each.Body.Dialect.Name
								&& &One.Operation == Operation
						});

						crate::Declare::Contract::Payload::PayloadRow::From_Body(Operation.clone(), crate::Declare::Contract::Payload::ContractPayload {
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
						})
					})
					.collect(),
			})
		})
		.collect();

	Ok(Summary::From_Body(
		String::from("Exchange.Catalog"),

		SummaryBody {
			Counts: Counts {
				Assemblies: Declarations.len(),

				Dialects: Dialects.len(),

				Capabilities,

				Materials,

				Assembly_Exports,

				Custom_Dialects: Custom.len(),

				Custom_Operations,

				Exports: Projected.len(),

				Unresolved: Resolution.Body.Unresolved.len(),

				Unresolved_Assembly,

				Unresolved_Custom,
			},

			Unresolved_Keys: crate::Resolve::Resolution::Unresolved_Keys::Fn(&Resolution),

			Elements,

			Custom: Custom_Rows,
		},
	))
}

use std::path::Path;

use bbtree::unsync::BBTreeSet;

use Composite::Vocabulary::Dialect::Operation::DialectOperation as Operation;

use crate::Catalog::Model::{
	Capability_Row::{
		self,
		CapabilityRow,
		ModelCapability_Row as Capability_RowBody,
	},
	Counts::ModelCountsRowType as Counts,
	Custom_Row::{self, CustomRow, ModelCustom_Row as Custom_RowBody},
	Element_Row::{self, ElementRow, ModelElement_Row as Element_RowBody},
	Summary::{CatalogSummary as Summary, ModelSummaryRowType as SummaryBody},
};
