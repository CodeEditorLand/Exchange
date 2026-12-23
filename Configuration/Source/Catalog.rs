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
//!   (`Declare::Material`, `Declare::Payload`); `Capability_Row`,
//!   `Element_Row`, `Custom_Row`, `Counts` and `Summary` are the catalog's own
//!   typed rows.
//! - `Render`, `Inline_Strings` and `Inline_Rows` are the one JSON layout
//!   implementation shared with `Generation::Json`; the generation catalog does
//!   not carry a second formatter.
//! - No persistence: the summary is rebuilt on every call; `Write` refreshes
//!   the checked-in file when it differs.

use std::{
	cell::Cell,
	collections::BTreeSet,
	io::Write as _,
	path::{Path, PathBuf},
};

use serde::Serialize;
use serde_json::ser::{Formatter, PrettyFormatter, Serializer};

/// One capability row of an Element assembly.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Capability_Row {
	/// Provided capability key.
	pub Key:String,

	/// Requirement keys the capability export carries.
	#[serde(serialize_with = "Inline_Strings")]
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
	#[serde(serialize_with = "Inline_Strings")]
	pub Requires:Vec<String>,

	/// One row per `Provides` key.
	#[serde(serialize_with = "Inline_Rows")]
	pub Capabilities:Vec<Capability_Row>,

	/// One row per material.
	#[serde(serialize_with = "Inline_Rows")]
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
	#[serde(serialize_with = "Inline_Strings")]
	pub Operations:Vec<String>,

	/// One projected payload row per operation.
	#[serde(serialize_with = "Inline_Rows")]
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
	#[serde(rename = "customDialectOperations")]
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
	#[serde(serialize_with = "Inline_Strings")]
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
///
/// The checked-in `Catalog.json` pins the inline scalar-array and flat
/// row-object layout; the typed serde rows preserve the field order and the
/// formatter selects inline separators for the marked values while every other
/// value uses two-space pretty indentation.
pub fn Json(Summary:&Summary) -> String {
	let Document = Catalog_Document {
		schema:"Exchange/Catalog",

		version:"1",

		counts:&Summary.Counts,

		unresolved_keys:Inline(Summary.Unresolved_Keys.as_slice()),

		elements:Summary.Elements.as_slice(),

		custom:Summary.Custom.as_slice(),
	};

	Render(&Document)
}

/// Render one catalog document with the shared deterministic layout.
///
/// `Catalog::Json` and `Generation::Json` reuse this renderer so the inline
/// scalar arrays, inline flat rows and two-space indentation stay one
/// implementation.
pub(crate) fn Render<T:Serialize>(Document:&T) -> String {
	let mut Out:Vec<u8> = Vec::new();

	let mut Writer = Serializer::with_formatter(
		&mut Out,
		Catalog_Formatter { Pretty:PrettyFormatter::new() },
	);

	if Document.serialize(&mut Writer).is_err() {
		return String::new();
	}

	drop(Writer);

	let mut Text = String::from_utf8(Out).unwrap_or_default();

	Text.push('\n');

	Text
}

/// Marks one serialized value to use the catalog's inline layout.
struct Inline<T>(T);

thread_local! {
	/// Nesting depth of values currently using the inline layout.
	static INLINE:Cell<usize> = Cell::new(0);
}

impl<T:Serialize> Serialize for Inline<T> {
	fn serialize<S>(&self, Serializer:S) -> Result<S::Ok, S::Error>
	where
		S: serde::Serializer, {
		INLINE.with(|Depth| Depth.set(Depth.get() + 1));

		let Outcome = self.0.serialize(Serializer);

		INLINE.with(|Depth| Depth.set(Depth.get() - 1));

		Outcome
	}
}

/// Whether the current serialized value uses the inline layout.
fn Inline_Active() -> bool { INLINE.with(|Depth| Depth.get() > 0) }

/// The catalog document with the checked-in `Catalog.json` field order.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Catalog_Document<'a> {
	schema:&'static str,

	version:&'static str,

	counts:&'a Counts,

	unresolved_keys:Inline<&'a [String]>,

	elements:&'a [Element_Row],

	custom:&'a [Custom_Row],
}

/// Serializes a string list inline.
pub(crate) fn Inline_Strings<S:serde::Serializer>(
	Values:&[String],

	Serializer:S,
) -> Result<S::Ok, S::Error> {
	Inline(Values).serialize(Serializer)
}

/// Serializes a pretty array whose rows are each inline.
pub(crate) fn Inline_Rows<T:Serialize, S:serde::Serializer>(
	Rows:&[T],

	Serializer:S,
) -> Result<S::Ok, S::Error> {
	let Wrapped:Vec<Inline<&T>> = Rows.iter().map(Inline).collect();

	Wrapped.serialize(Serializer)
}

/// Pretty JSON formatter that switches to inline separators inside `Inline`
/// values, preserving the checked-in `Catalog.json` layout.
struct Catalog_Formatter {
	Pretty:PrettyFormatter<'static>,
}

impl Formatter for Catalog_Formatter {
	fn begin_array<W:?Sized + std::io::Write>(
		&mut self,

		Writer:&mut W,
	) -> std::io::Result<()> {
		if Inline_Active() {
			Writer.write_all(b"[")
		} else {
			self.Pretty.begin_array(Writer)
		}
	}

	fn end_array<W:?Sized + std::io::Write>(
		&mut self,

		Writer:&mut W,
	) -> std::io::Result<()> {
		if Inline_Active() {
			Writer.write_all(b"]")
		} else {
			self.Pretty.end_array(Writer)
		}
	}

	fn begin_array_value<W:?Sized + std::io::Write>(
		&mut self,

		Writer:&mut W,

		First:bool,
	) -> std::io::Result<()> {
		if Inline_Active() {
			if First { Ok(()) } else { Writer.write_all(b", ") }
		} else {
			self.Pretty.begin_array_value(Writer, First)
		}
	}

	fn end_array_value<W:?Sized + std::io::Write>(
		&mut self,

		Writer:&mut W,
	) -> std::io::Result<()> {
		if Inline_Active() {
			Ok(())
		} else {
			self.Pretty.end_array_value(Writer)
		}
	}

	fn begin_object<W:?Sized + std::io::Write>(
		&mut self,

		Writer:&mut W,
	) -> std::io::Result<()> {
		if Inline_Active() {
			Writer.write_all(b"{")
		} else {
			self.Pretty.begin_object(Writer)
		}
	}

	fn end_object<W:?Sized + std::io::Write>(
		&mut self,

		Writer:&mut W,
	) -> std::io::Result<()> {
		if Inline_Active() {
			Writer.write_all(b"}")
		} else {
			self.Pretty.end_object(Writer)
		}
	}

	fn begin_object_key<W:?Sized + std::io::Write>(
		&mut self,

		Writer:&mut W,

		First:bool,
	) -> std::io::Result<()> {
		if Inline_Active() {
			if First { Ok(()) } else { Writer.write_all(b", ") }
		} else {
			self.Pretty.begin_object_key(Writer, First)
		}
	}

	fn end_object_key<W:?Sized + std::io::Write>(
		&mut self,

		Writer:&mut W,
	) -> std::io::Result<()> {
		if Inline_Active() {
			Ok(())
		} else {
			self.Pretty.end_object_key(Writer)
		}
	}

	fn begin_object_value<W:?Sized + std::io::Write>(
		&mut self,

		Writer:&mut W,
	) -> std::io::Result<()> {
		if Inline_Active() {
			Writer.write_all(b": ")
		} else {
			self.Pretty.begin_object_value(Writer)
		}
	}

	fn end_object_value<W:?Sized + std::io::Write>(
		&mut self,

		Writer:&mut W,
	) -> std::io::Result<()> {
		if Inline_Active() {
			Ok(())
		} else {
			self.Pretty.end_object_value(Writer)
		}
	}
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
