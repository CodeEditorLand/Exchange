//! # LibraryExchange::Atlas::Walk: walk one directory tree
//!
//! ## Contract
//!
//! - `Fn(Dir, ID, Nodes) -> Result<(), String>`: walks one directory tree,
//!   skipping hidden and `Skip::Const` directories, and emits `Directory`,
//!   `File` and parsed `Declaration` nodes.
//!
//! ## Limits
//!
//! - Structural plus declaration-level; a parse failure keeps the file node and
//!   skips its declarations.

/// Walk one directory tree.
pub(super) fn Fn(
	Dir:&Path,

	ID:&str,

	Nodes:&mut Vec<Node::Struct>,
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

			let Child = format!("{ID}/{Name}");

			Nodes.push(Node::New::Fn(&Child, "Directory", Some(ID), &[]));

			Fn(&Entry, &Child, Nodes)?;

			continue;
		}

		if !Entry.is_file() {
			continue;
		}

		let Extension =
			Entry.extension().and_then(|Each| Each.to_str()).unwrap_or("");

		let Child = format!("{ID}/{Name}");

		Nodes.push(Node::New::Fn(
			&Child,

			"File",

			Some(ID),

			&[("extension", Extension)],
		));

		if matches!(
			Extension,

			"rs" | "ts" | "tsx" | "mts" | "cts" | "js" | "jsx" | "mjs" | "cjs"
		) {
			if let Ok(Summary) = Syntactic::Fn::Fn(&Entry) {
				for (Index, Item) in Summary.Body.Items.iter().enumerate() {
					let Item_Name = Item.Body.Name.replace(',', ";");

					Nodes.push(Node::New::Fn(
						&format!("{Child}#declaration:{Index}"),

						"Declaration",

						Some(&Child),

						&[
							("kind", &Item.Body.Kind),

							("language", &Summary.Body.Language),

							("name", &Item_Name),
						],
					));
				}
			}
		}
	}

	Ok(())
}

use std::path::Path;

use Composite::Structure::Atlas::Node;

use super::Skip;
