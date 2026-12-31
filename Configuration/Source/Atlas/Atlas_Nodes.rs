//! # LibraryExchange::Atlas::Atlas_Nodes: scan AtlasNodes files
//!
//! ## Contract
//!
//! - `Fn(Root) -> Result<Vec<Node>, String>`: scan every Element's
//!   `AtlasNodes.rs`/`.ts` without walking the whole tree.
//!
//! ## Limits
//!
//! - Reads only files named `AtlasNodes.rs` or `AtlasNodes.ts`.

/// Scan every Element's `AtlasNodes.rs`/`.ts` without walking the whole tree.
pub fn Fn(Root:&Path) -> Result<Vec<Node>, String> {
	let mut Nodes:Vec<Node> = Vec::new();

	let Elements = Root.join("Element");

	if Elements.is_dir() {
		Atlas_Nodes_Walk::Fn(&Elements, Root, &mut Nodes)?;
	}

	Ok(Nodes)
}

use std::path::Path;

use Composite::Structure::Atlas::Node::AtlasNode as Node;

use super::Atlas_Nodes_Walk;
