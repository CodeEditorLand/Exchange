//! # LibraryExchange::Atlas: ingest the codebase into one nested graph
//!
//! ## Contract
//!
//! - `Fn(<Root>) -> Result<Atlas, String>`: walks the source groups under
//!   `<Root>` and emits `Directory`, `File` and parsed `Declaration` nodes;
//!   adds the Exchange dialect/export catalog under
//!   `Land/Element/Exchange/Catalog`; adds `Land/Self`.
//! - `MUST` skip hidden and every directory of the shared `Runtime::Walk::Skip`
//!   fence (`Skip::Const` is its generated projection, including the generic
//!   `vendor`, `obj`, `coverage` and `.cargo` caches) and refuse an atlas with
//!   duplicate ids or missing parents.
//! - `MUST` derive the atlas from the current tree on every call; no node list
//!   is hand-maintained.
//!
//! ## Limits
//!
//! - Structural plus declaration-level, not semantic: a Rust/TS parse failure
//!   keeps the file node and skips its declarations.
//! - The semantic catalog covers Exchange dialects and exports, every scanned
//!   Element assembly (materials, capabilities, requirements and their
//!   cross-Element providers), Store families and Element `AtlasNodes`
//!   declarations; other Elements' internal graphs are represented structurally
//!   for now.
//! - No persistence; the atlas is in memory and can be published later.

/// Build the atlas for one Land root.
pub fn Fn(Root: &Path) -> Result<Atlas, String> {

	let mut Nodes: Vec<Node::Struct> = vec![Node::New::Fn("Land", "Workspace", None, &[])];

	for Group in Groups::Const {
		let Path = Root.join(Group);

		if !Path.is_dir() {
			continue;
		}

		let ID = format!("Land/{Group}");

		Nodes.push(Node::New::Fn(&ID, "Directory", Some("Land"), &[]));

		Walk::Fn(&Path, &ID, &mut Nodes)?;
	}

	Nodes.extend(Atlas_Nodes::Fn(Root)?);

	Semantic::Fn(Root, &mut Nodes)?;

	Nodes.push(Node::New::Fn(
		"Land/Self",

		"Self",

		Some("Land"),

		&[
			("ingestor", "Exchange::Atlas"),

			("model", "Composite::Structure::Atlas"),
		],
	));

	Atlas::New(Nodes)
}

pub mod Assembly_Nodes;

pub mod Atlas_Nodes;

pub mod Atlas_Nodes_Walk;

pub mod Groups;

pub mod Node_ID;

pub mod Semantic;

pub mod Skip;

pub mod Store_Family_Nodes;

pub mod Walk;

use std::path::Path;

use Composite::Structure::Atlas::{
	Atlas::AtlasAtlas as Atlas,
	Node,
};
