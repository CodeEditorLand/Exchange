//! # LibraryExchange::Atlas: ingest the codebase into one nested graph
//!
//! ## Contract
//!
//! - `Fn(<Root>) -> Result<Atlas, String>`: walks the source groups under
//!   `<Root>` and emits `Directory`, `File` and parsed `Declaration` nodes;
//!   adds the Exchange dialect/export catalog under
//!   `Land/Element/Exchange/Catalog`; adds `Land/Self`.
//! - `MUST` skip hidden and heavy/vendored directories (`Target`,
//!   `node_modules`, `Dependency`, `.git`, `.turbo`, `.cargo`, `dist`, `build`,
//!   `out`, `obj`, `vendor`) and refuse an atlas with duplicate ids or missing
//!   parents.
//! - `MUST` derive the atlas from the current tree on every call; no node list
//!   is hand-maintained.
//!
//! ## Limits
//!
//! - Structural plus declaration-level, not semantic: a Rust/TS parse failure
//!   keeps the file node and skips its declarations.
//! - The semantic catalog covers Exchange dialects and exports only; other
//!   Elements' internal graphs are represented structurally for now.
//! - No persistence; the atlas is in memory and can be published later.

use std::{collections::BTreeMap, path::Path};

use Composite::Atlas::{Atlas, Node};

/// Directories never walked.
const Skip:&[&str] = &[
	"Target",
	"target",
	"node_modules",
	"Dependency",
	".git",
	".turbo",
	".cargo",
	"dist",
	"build",
	"out",
	"obj",
	"vendor",
];

/// Source groups walked from the Land root.
const Groups:&[&str] = &[
	"Element",
	"Substrate",
	"Container",
	"Documentation",
	"Model",
	"Require",
	"Script",
	"Generated",
];

/// Build the atlas for one Land root.
pub fn Fn(Root:&Path) -> Result<Atlas, String> {
	let mut Nodes:Vec<Node> = vec![Node::New("Land", "Workspace", None, &[])];

	for Group in Groups {
		let Path = Root.join(Group);

		if !Path.is_dir() {
			continue;
		}

		let ID = format!("Land/{Group}");

		Nodes.push(Node::New(&ID, "Directory", Some("Land"), &[]));

		Walk(&Path, &ID, &mut Nodes)?;
	}

	Nodes.extend(Atlas_Nodes(Root)?);

	Semantic(Root, &mut Nodes)?;

	Nodes.push(Node::New(
		"Land/Self",
		"Self",
		Some("Land"),
		&[("ingestor", "Exchange::Atlas"), ("model", "Composite::Atlas")],
	));

	Atlas::New(Nodes)
}

/// Walk one directory tree.
fn Walk(Dir:&Path, ID:&str, Nodes:&mut Vec<Node>) -> Result<(), String> {
	for Entry in Hosted::Walk::Entries::Fn(Dir) {
		let Some(Name) =
			Entry.file_name().map(|Each| Each.to_string_lossy().to_string())
		else {
			continue;
		};

		if Name.starts_with('.') {
			continue;
		}

		if Entry.is_dir() {
			if Skip.contains(&Name.as_str()) {
				continue;
			}

			let Child = format!("{ID}/{Name}");

			Nodes.push(Node::New(&Child, "Directory", Some(ID), &[]));

			Walk(&Entry, &Child, Nodes)?;

			continue;
		}

		if !Entry.is_file() {
			continue;
		}

		let Extension =
			Entry.extension().and_then(|Each| Each.to_str()).unwrap_or("");

		let Child = format!("{ID}/{Name}");

		Nodes.push(Node::New(
			&Child,
			"File",
			Some(ID),
			&[("extension", Extension)],
		));

		if matches!(
			Extension,
			"rs" | "ts" | "tsx" | "mts" | "cts" | "js" | "jsx" | "mjs" | "cjs"
		) {
			if let Ok(Summary) = Syntactic::Fn(&Entry) {
				for (Index, Item) in Summary.Items.iter().enumerate() {
					let Declaration = format!("{Child}#declaration:{Index}");

					let Item_Name = Item.Name.replace(',', ";");

					Nodes.push(Node::New(
						&Declaration,
						"Declaration",
						Some(&Child),
						&[
							("kind", &Item.Kind),
							("language", &Summary.Language),
							("name", &Item_Name),
						],
					));
				}
			}
		}
	}

	Ok(())
}

/// Scan every Element's `AtlasNodes.rs`/`.ts` without walking the whole tree.
pub fn Atlas_Nodes(Root:&Path) -> Result<Vec<Node>, String> {
	let mut Nodes:Vec<Node> = Vec::new();

	let Elements = Root.join("Element");

	if Elements.is_dir() {
		Atlas_Nodes_Walk(&Elements, Root, &mut Nodes)?;
	}

	Ok(Nodes)
}

/// Walk one Element tree for Atlas node files.
fn Atlas_Nodes_Walk(
	Dir:&Path,

	Root:&Path,

	Nodes:&mut Vec<Node>,
) -> Result<(), String> {
	for Entry in Hosted::Walk::Entries::Fn(Dir) {
		let Some(Name) =
			Entry.file_name().map(|Each| Each.to_string_lossy().to_string())
		else {
			continue;
		};

		if Name.starts_with('.') {
			continue;
		}

		if Entry.is_dir() {
			if Skip.contains(&Name.as_str()) {
				continue;
			}

			Atlas_Nodes_Walk(&Entry, Root, Nodes)?;

			continue;
		}

		if matches!(Name.as_str(), "AtlasNodes.rs" | "AtlasNodes.ts") {
			if let Some(Raw) = crate::Declare::Nodes(&Entry)? {
				let Base = Node_ID(&Entry.to_string_lossy(), Root);

				Nodes.extend(Composite::Atlas::Atlas::Parse_Nodes(
					&Raw,
					Some(&Base),
				)?);
			}
		}
	}

	Ok(())
}

/// Add the Exchange dialect/export catalog under
/// `Land/Element/Exchange/Catalog`.
fn Semantic(Root:&Path, Nodes:&mut Vec<Node>) -> Result<(), String> {
	let Declarations = crate::Scan::Fn(Root)?;

	let Dialects = crate::Dialects::All(&Declarations, Root)?;

	let Exports = crate::Project::Fn(&Declarations, Root)?;

	let mut Dialect_Sources:BTreeMap<String, String> = BTreeMap::new();

	for Each in &Declarations {
		Dialect_Sources.insert(
			crate::Dialects::Name(&Each.Element),
			Node_ID(&Each.Source, Root),
		);
	}

	for Each in crate::Dialects::Custom(Root)? {
		Dialect_Sources
			.insert(Each.Dialect.Name.clone(), Node_ID(&Each.Source, Root));
	}

	let Owner = "Land/Element/Exchange";

	if Nodes.iter().any(|Each| Each.ID == Owner) {
		let Catalog = format!("{Owner}/Catalog");

		Nodes.push(Node::New(
			&Catalog,
			"Catalog",
			Some(Owner),
			&[("model", "Exchange::Dialects")],
		));

		for Each in &Dialects {
			let Dialect = format!("{Catalog}/Dialect/{}", Each.Name);

			let mut Attributes:Vec<(&str, &str)> =
				vec![("version", &Each.Version)];

			if let Some(Source) = Dialect_Sources.get(&Each.Name) {
				Attributes.push(("source", Source));
			}

			Nodes.push(Node::New(
				&Dialect,
				"Dialect",
				Some(&Catalog),
				&Attributes,
			));

			for Operation in &Each.Operations {
				Nodes.push(Node::New(
					&format!("{Dialect}/{Operation}"),
					"Operation",
					Some(&Dialect),
					&[],
				));
			}
		}

		for Each in &Exports {
			let Export = format!("{Catalog}/Export/{}", Each.ID);

			let Source = Node_ID(&Each.Source, Root);

			Nodes.push(Node::New(
				&Export,
				"Export",
				Some(&Catalog),
				&[
					("dialect", &Each.Dialect),
					("inputs", &Each.Inputs.join(";")),
					("operation", &Each.Operation),
					("outputs", &Each.Outputs.join(";")),
					("provides", &Each.Provides.join(";")),
					("requires", &Each.Requires.join(";")),
					("schema", &Each.Schema),
					("source", &Source),
					("version", &Each.Version),
				],
			));
		}
	}

	let Store_Owner = "Land/Substrate/Store";

	if Nodes.iter().any(|Each| Each.ID == Store_Owner) {
		let Catalog = format!("{Store_Owner}/Catalog");

		Nodes.push(Node::New(
			&Catalog,
			"Catalog",
			Some(Store_Owner),
			&[("model", "Store::Family")],
		));

		Nodes.extend(Store_Family_Nodes());
	}

	Ok(())
}

/// The Store family semantic nodes, shared by the Atlas and Recurse.
pub fn Store_Family_Nodes() -> Vec<Node> {
	let mut Out:Vec<Node> = Vec::new();

	for Each in Store::Family::All() {
		let ID = format!("Land/Substrate/Store/Catalog/Family/{}", Each.Name);

		let Fields = Each.Field.join(";");

		let Projection = Each.Projection.unwrap_or("");

		Out.push(Node::New(
			&ID,
			"Family",
			Some("Land/Substrate/Store/Catalog"),
			&[
				("check", Each.Check),
				("fields", &Fields),
				("projection", Projection),
				("schema", Each.Schema),
				("subject", Each.Subject),
				("title", Each.Title),
				("visibility", Each.Visibility),
			],
		));
	}

	Out
}

/// Turn a declaration source path into a file-node id under `Land`.
fn Node_ID(Source:&str, Root:&Path) -> String {
	let Path = Path::new(Source);

	let Relative = Path.strip_prefix(Root).unwrap_or(Path);

	let Text = Relative.to_string_lossy().replace('\\', "/");

	format!("Land/{}", Text.trim_start_matches("./"))
}
