//! # LibraryExchange::Atlas::Atlas_Nodes_Walk: walk an Element tree
//!
//! ## Contract
//!
//! - `Fn(Dir, Root, Nodes) -> Result<(), String>`: walk one Element tree for
//!   `AtlasNodes.rs`/`.ts` files and parse their nodes.
//!
//! ## Limits
//!
//! - Skips hidden and `Skip::Const` directories.

/// Walk one Element tree for Atlas node files.
pub(super) fn Fn(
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
			if Skip::Const.contains(&Name.as_str()) {
				continue;
			}

			Fn(&Entry, Root, Nodes)?;

			continue;
		}

		if matches!(Name.as_str(), "AtlasNodes.rs" | "AtlasNodes.ts") {
			if let Some(Raw) = crate::Declare::Nodes::Fn(&Entry)? {
				let Base = Node_ID::Fn(&Entry.to_string_lossy(), Root);

				Nodes.extend(Composite::Structure::Atlas::Atlas::Struct::Parse_Nodes(
					&Raw,
					Some(&Base),
				)?);
			}
		}
	}

	Ok(())
}

use std::path::Path;

use Composite::Structure::Atlas::Node::Struct as Node;

use super::Node_ID;

use super::Skip;
