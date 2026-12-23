//! # LibraryExchange::Catalog: the Exchange catalog summary
//!
//! ## Contract
//!
//! - `Fn(<Root>) -> Result<Summary, String>`: scans every Element assembly and
//!   custom dialect, projects the exports, resolves requirements and returns
//!   the catalog summary: pinned counts, per-Element capability/material rows,
//!   custom `EXPORTS` payloads and the unresolved keys.
//! - `Json(<Summary>) -> String`: renders the deterministic pretty JSON written
//!   to `Element/Exchange/Configuration/Generated/Catalog.json`.
//! - `Write(<Root>, <Summary>) -> Result<PathBuf, String>`: writes that JSON
//!   through `Hosted::File::Write::Fn` and returns the path.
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
//!   (`Declare::Material`, `Declare::Payload`); `Capability_Row`, `Element_Row`,
//!   `Custom_Row`, `Counts` and `Summary` are the catalog's own typed rows.
//! - No persistence: the summary is rebuilt on every call; `Write` refreshes
//!   the checked-in file when it differs.

use std::{
	collections::BTreeSet,
	path::{Path, PathBuf},
};

use serde::Serialize;
use serde_json::ser::{Formatter, Serializer};

/// One capability row of an Element assembly.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Capability_Row {
	/// Provided capability key.
	pub Key:String,

	/// Requirement keys the capability export carries.
	pub Requires:Vec<String>,
}

/// One Element's assembly summary.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Element_Row {
	/// Element name.
	pub Element:String,

	/// The Element's assembly dialect.
	pub Dialect:String,

	/// Declaration site relative to the Land root.
	pub Source:String,

	/// Requirement keys the assembly declares.
	pub Requires:Vec<String>,

	/// One row per `Provides` key.
	pub Capabilities:Vec<Capability_Row>,

	/// One row per material.
	pub Materials:Vec<crate::Declare::Material>,
}

/// One custom dialect summary.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Custom_Row {
	/// Owning Element name.
	pub Owner:String,

	/// The declared dialect.
	pub Dialect:String,

	/// The declared dialect version.
	pub Version:String,

	/// Declaration site relative to the Land root.
	pub Source:String,

	/// Operations the dialect declares, in declaration order.
	pub Operations:Vec<String>,

	/// One projected payload row per operation.
	pub Exports:Vec<crate::Declare::Payload>,
}

/// The pinned catalog counts.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Counts {
	/// Element assemblies with an `Assembly.rs`.
	pub Assemblies:usize,

	/// Assembly plus custom dialects.
	pub Dialects:usize,

	/// Projected `capability` exports.
	pub Capabilities:usize,

	/// Projected `material` exports.
	pub Materials:usize,

	/// `capability` plus `material` exports.
	pub Assembly_Exports:usize,

	/// Custom `Export.rs`/`Export.ts` dialects.
	pub Custom_Dialects:usize,

	/// Projected custom dialect operation exports.
	pub Custom_Operations:usize,

	/// Every projected export.
	pub Exports:usize,

	/// Every unresolved requirement edge.
	pub Unresolved:usize,

	/// Unresolved edges from assembly exports.
	pub Unresolved_Assembly:usize,

	/// Unresolved edges from custom dialect operations.
	pub Unresolved_Custom:usize,
}

/// The whole Exchange catalog summary.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Summary {
	/// The pinned counts.
	pub Counts:Counts,

	/// Distinct unresolved requirement keys, sorted.
	pub Unresolved_Keys:Vec<String>,

	/// One row per Element assembly, sorted by Element.
	pub Elements:Vec<Element_Row>,

	/// One row per custom dialect, sorted by dialect name.
	pub Custom:Vec<Custom_Row>,
}

/// The catalog summary path under a Land root.
pub fn Generated(Root:&Path) -> PathBuf {
	Root.join("Element")
		.join("Exchange")
		.join("Configuration")
		.join("Generated")
		.join("Catalog.json")
}

/// Build the catalog summary from source.
pub fn Fn(Root:&Path) -> Result<Summary, String> {
	let Declarations = crate::Scan::Fn(Root)?;

	let Projected = crate::Project::Fn(&Declarations, Root)?;

	let Dialects = crate::Dialects::All(&Declarations, Root)?;

	let Custom = crate::Dialects::Custom(Root)?;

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

				Dialect:crate::Dialects::Name(&Each.Element),

				Source:Relative(&Each.Source, Root),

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

				Source:Relative(&Each.Source, Root),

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

						crate::Declare::Payload {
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

/// Render the deterministic catalog summary JSON.
pub fn Json(Summary:&Summary) -> String {
	let Counts = &Summary.Counts;

	let mut Out = String::new();

	Out.push_str("{\n");
	Out.push_str("  \"schema\": \"Exchange/Catalog\",\n");
	Out.push_str("  \"version\": \"1\",\n");
	Out.push_str("  \"counts\": {\n");
	Out.push_str(&format!(
		"    \"assemblies\": {},\n",
		Inline_Text(&Counts.Assemblies)
	));
	Out.push_str(&format!(
		"    \"dialects\": {},\n",
		Inline_Text(&Counts.Dialects)
	));
	Out.push_str(&format!(
		"    \"capabilities\": {},\n",
		Inline_Text(&Counts.Capabilities)
	));
	Out.push_str(&format!(
		"    \"materials\": {},\n",
		Inline_Text(&Counts.Materials)
	));
	Out.push_str(&format!(
		"    \"assemblyExports\": {},\n",
		Inline_Text(&Counts.Assembly_Exports)
	));
	Out.push_str(&format!(
		"    \"customDialects\": {},\n",
		Inline_Text(&Counts.Custom_Dialects)
	));
	Out.push_str(&format!(
		"    \"customDialectOperations\": {},\n",
		Inline_Text(&Counts.Custom_Operations)
	));
	Out.push_str(&format!(
		"    \"exports\": {},\n",
		Inline_Text(&Counts.Exports)
	));
	Out.push_str(&format!(
		"    \"unresolved\": {},\n",
		Inline_Text(&Counts.Unresolved)
	));
	Out.push_str(&format!(
		"    \"unresolvedAssembly\": {},\n",
		Inline_Text(&Counts.Unresolved_Assembly)
	));
	Out.push_str(&format!(
		"    \"unresolvedCustom\": {}\n",
		Inline_Text(&Counts.Unresolved_Custom)
	));
	Out.push_str("  },\n");
	Out.push_str(&format!(
		"  \"unresolvedKeys\": {},\n",
		Inline_Text(&Summary.Unresolved_Keys)
	));
	Out.push_str("  \"elements\": [\n");

	for (Index, Each) in Summary.Elements.iter().enumerate() {
		Out.push_str("    {\n");
		Out.push_str(&format!(
			"      \"element\": {},\n",
			Inline_Text(&Each.Element)
		));
		Out.push_str(&format!(
			"      \"dialect\": {},\n",
			Inline_Text(&Each.Dialect)
		));
		Out.push_str(&format!(
			"      \"source\": {},\n",
			Inline_Text(&Each.Source)
		));
		Out.push_str(&format!(
			"      \"requires\": {},\n",
			Inline_Text(&Each.Requires)
		));
		Out.push_str("      \"capabilities\": [\n");

		for (CIndex, Capability) in Each.Capabilities.iter().enumerate() {
			Out.push_str(&format!("        {}", Inline_Text(Capability)));

			if CIndex + 1 < Each.Capabilities.len() {
				Out.push(',');
			}

			Out.push('\n');
		}

		Out.push_str("      ],\n");
		Out.push_str("      \"materials\": [\n");

		for (MIndex, Material) in Each.Materials.iter().enumerate() {
			Out.push_str(&format!("        {}", Inline_Text(Material)));

			if MIndex + 1 < Each.Materials.len() {
				Out.push(',');
			}

			Out.push('\n');
		}

		Out.push_str("      ]\n");
		Out.push_str("    }");

		if Index + 1 < Summary.Elements.len() {
			Out.push(',');
		}

		Out.push('\n');
	}

	Out.push_str("  ],\n");
	Out.push_str("  \"custom\": [\n");

	for (Index, Each) in Summary.Custom.iter().enumerate() {
		Out.push_str("    {\n");
		Out.push_str(&format!(
			"      \"owner\": {},\n",
			Inline_Text(&Each.Owner)
		));
		Out.push_str(&format!(
			"      \"dialect\": {},\n",
			Inline_Text(&Each.Dialect)
		));
		Out.push_str(&format!(
			"      \"version\": {},\n",
			Inline_Text(&Each.Version)
		));
		Out.push_str(&format!(
			"      \"source\": {},\n",
			Inline_Text(&Each.Source)
		));
		Out.push_str(&format!(
			"      \"operations\": {},\n",
			Inline_Text(&Each.Operations)
		));
		Out.push_str("      \"exports\": [\n");

		for (EIndex, Payload) in Each.Exports.iter().enumerate() {
			Out.push_str(&format!("        {}", Inline_Text(Payload)));

			if EIndex + 1 < Each.Exports.len() {
				Out.push(',');
			}

			Out.push('\n');
		}

		Out.push_str("      ]\n");
		Out.push_str("    }");

		if Index + 1 < Summary.Custom.len() {
			Out.push(',');
		}

		Out.push('\n');
	}

	Out.push_str("  ]\n");
	Out.push_str("}\n");

	Out
}

/// Inline JSON formatter with `": "` and `", "` separators, matching the
/// catalog's deterministic inline scalar-array and flat row-object layout.
struct Inline;

impl Formatter for Inline {
	fn begin_array<W:?Sized + std::io::Write>(
		&mut self,

		Writer:&mut W,
	) -> std::io::Result<()> {
		Writer.write_all(b"[")
	}

	fn end_array<W:?Sized + std::io::Write>(
		&mut self,

		Writer:&mut W,
	) -> std::io::Result<()> {
		Writer.write_all(b"]")
	}

	fn begin_array_value<W:?Sized + std::io::Write>(
		&mut self,

		Writer:&mut W,

		First:bool,
	) -> std::io::Result<()> {
		if First { Ok(()) } else { Writer.write_all(b", ") }
	}

	fn begin_object<W:?Sized + std::io::Write>(
		&mut self,

		Writer:&mut W,
	) -> std::io::Result<()> {
		Writer.write_all(b"{")
	}

	fn end_object<W:?Sized + std::io::Write>(
		&mut self,

		Writer:&mut W,
	) -> std::io::Result<()> {
		Writer.write_all(b"}")
	}

	fn begin_object_key<W:?Sized + std::io::Write>(
		&mut self,

		Writer:&mut W,

		First:bool,
	) -> std::io::Result<()> {
		if First { Ok(()) } else { Writer.write_all(b", ") }
	}

	fn begin_object_value<W:?Sized + std::io::Write>(
		&mut self,

		Writer:&mut W,
	) -> std::io::Result<()> {
		Writer.write_all(b": ")
	}
}

/// Renders one typed value as inline JSON with the catalog's spacing.
fn Inline_Text<T:Serialize + ?Sized>(Value:&T) -> String {
	let mut Out:Vec<u8> = Vec::new();

	let mut Writer = Serializer::with_formatter(&mut Out, Inline);

	if Value.serialize(&mut Writer).is_err() {
		return String::new();
	}

	String::from_utf8(Out).unwrap_or_default()
}

/// Write the catalog summary JSON under the Land root.
pub fn Write(Root:&Path, Summary:&Summary) -> Result<PathBuf, String> {
	let At = Generated(Root);

	Hosted::File::Write::Fn(&At, &Json(Summary))?;

	Ok(At)
}

/// Turn an absolute declaration path into a forward-slash relative path.
fn Relative(Source:&str, Root:&Path) -> String {
	let Path = Path::new(Source);

	let Relative = Path.strip_prefix(Root).unwrap_or(Path);

	Relative.to_string_lossy().replace('\\', "/")
}
