//! # LibraryExchange::Checks::Atlas::Atlas_Checks: one per node
//!
//! ## Contract
//!
//! - `Fn(Atlas) -> Vec<Atlas_Check::Struct>`: one check per atlas node.
//!
//! ## Limits
//!
//! - Generated in memory; depth falls back to 0 when the node is missing.

/// Generate one check per atlas node.
pub fn Fn(Atlas:&Atlas) -> Vec<Atlas_Check> {

	Atlas
		.Nodes
		.iter()
		.map(|Each| {
			Atlas_Check {
				ID:Each.ID.clone(),

				Parent:Each.Parent.clone(),

				Depth:Atlas.Depth(&Each.ID).unwrap_or(0),
			}
		})
		.collect()
}

use Composite::Structure::Atlas::Atlas::Struct as Atlas;

use super::Atlas_Check::Struct as Atlas_Check;
