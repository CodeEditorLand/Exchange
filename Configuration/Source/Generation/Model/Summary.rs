//! # LibraryExchange::Generation::Model::Summary: the generation summary
//!
//! ## Contract
//!
//! - `Struct`: the derived generation catalog summary.
//!
//! ## Limits
//!
//! - A data shape only; `Generation::Fn` fills it.

/// The derived generation catalog summary.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Struct {

	/// The derived counts.
	pub Counts:Counts,

	/// One row per registry owner, sorted by owner name.
	pub Owners:Vec<Owner_Row>,

	/// One row per registry generator, sorted by generator id.
	pub Generators:Vec<Generator_Row>,

	/// Output paths whose duplicate producer the registry `Overlaps` rows
	/// allowlist, sorted.
	pub Overlaps:Vec<String>,
}

use super::{
	Counts::Struct as Counts,
	Generator_Row::Struct as Generator_Row,
	Owner_Row::Struct as Owner_Row,
};
