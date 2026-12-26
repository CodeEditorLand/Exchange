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
		if Atlas.Find(&Each.ID).is_none() {
			return Err(format!("atlas check `{}` has no node", Each.ID));
		}

		if let Some(Parent) = &Each.Parent {
			if Atlas.Find(Parent).is_none() {
				return Err(format!(
					"atlas check `{}` names missing parent `{Parent}`",

					Each.ID
				));
			}
		}

		if Each.Depth > Atlas.Count() {
			return Err(format!(
				"atlas check `{}` has impossible depth {}",

				Each.ID, Each.Depth
			));
		}
	}

	Ok(())
}

use Composite::Structure::Atlas::Atlas::Struct as Atlas;

use super::Atlas_Checks;
