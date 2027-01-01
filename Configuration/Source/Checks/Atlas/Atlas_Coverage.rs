//! # LibraryExchange::Checks::Atlas::Atlas_Coverage: check atlas coverage
//!
//! ## Contract
//!
//! - `Fn(Atlas) -> Result<(), String>`: check that the atlas checks cover every
//!   node and every parent resolves.
//!
//! ## Limits
//!
//! - Reports the first failure; it does not list all failures.

/// Check that the atlas checks cover every node and every parent resolves.
pub fn Fn(Atlas:&Atlas) -> Result<(), String> {

	let Checks = Atlas_Checks::Fn(Atlas);

	if Checks.len() != Atlas.Count() {
		return Err(format!(
			"atlas checks: {} for {} nodes",

			Checks.len(),

			Atlas.Count()
		));
	}

	for Each in &Checks {
		if Atlas.Find(&Each.Body.ID).is_none() {
			return Err(format!("atlas check `{}` has no node", Each.Body.ID));
		}

		if let Some(Parent) = &Each.Body.Parent {
			if Atlas.Find(Parent).is_none() {
				return Err(format!(
					"atlas check `{}` names missing parent `{Parent}`",

					Each.Body.ID
				));
			}
		}

		if Each.Body.Depth > Atlas.Count() {
			return Err(format!(
				"atlas check `{}` has impossible depth {}",

				Each.Body.ID, Each.Body.Depth
			));
		}
	}

	Ok(())
}

use Composite::Structure::Atlas::Atlas::AtlasAtlas as Atlas;

use super::Atlas_Checks;
