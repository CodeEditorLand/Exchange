//! # LibraryExchange::Generation::Model::Summary: the generation summary
//!
//! ## Contract
//!
//! - `Struct`: the derived generation catalog summary.
//!
//! ## Limits
//!
//! - A data shape only; `Generation::Fn` fills it.

use serde::Serialize;

use super::Counts::Struct as Counts;
use super::Generator_Row::Struct as Generator_Row;
use super::Owner_Row::Struct as Owner_Row;

/// The derived generation catalog summary.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Struct {
	/// The derived counts.
	pub Counts:Counts,

	/// One row per registry owner, sorted by owner name.
	pub Owners:Vec<Owner_Row>,

	/// One row per registry generator, sorted by generator id.
	pub Generators:Vec<Generator_Row>,
}
