//! # LibraryExchange::Checks::Atlas::Atlas_Checks: one per node
//!
//! ## Contract
//!
//! - `Fn(Atlas) -> Vec<Atlas_Check::AtlasCheckRow>`: one check per atlas node.
//!
//! ## Limits
//!
//! - Generated in memory; depth falls back to 0 when the node is missing.

/// Generate one check per atlas node.
pub fn Fn(Atlas: &Atlas) -> Vec<AtlasCheckRow> {
	Atlas
		.Nodes
		.iter()
		.map(|Each| {
			AtlasCheckRow::From_Body(
				Each.Body.ID.clone(),
				Atlas_Check {
					ID: Each.Body.ID.clone(),

					Parent: Each.Body.Parent.clone(),

					Depth: Atlas.Depth(&Each.Body.ID).unwrap_or(0),
				},
			)
		})
		.collect()
}

use Composite::Structure::Atlas::Atlas::AtlasAtlas as Atlas;

use super::Atlas_Check::{AtlasAtlas_Check as Atlas_Check, AtlasCheckRow};
