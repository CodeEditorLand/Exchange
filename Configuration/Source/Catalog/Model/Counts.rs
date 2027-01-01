//! # LibraryExchange::Catalog::Model::Counts: the derived catalog counts
//!
//! ## Contract
//!
//! - `ModelCountsRowType`: the derived catalog counts.
//!
//! ## Limits
//!
//! - A data shape only; `Catalog::Fn` fills it.

/// The derived catalog counts.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ModelCountsRowType {
	/// Element assemblies with an `Assembly.rs`.
	pub Assemblies: usize,

	/// Assembly plus custom dialects.
	pub Dialects: usize,

	/// Projected `capability` exports.
	pub Capabilities: usize,

	/// Projected `material` exports.
	pub Materials: usize,

	/// `capability` plus `material` exports.
	pub Assembly_Exports: usize,

	/// Custom `Export.rs`/`Export.ts` dialects.
	pub Custom_Dialects: usize,

	/// Projected custom dialect operation exports.
	pub Custom_Operations: usize,

	/// Every projected export.
	pub Exports: usize,

	/// Every unresolved requirement edge.
	pub Unresolved: usize,

	/// Unresolved edges from assembly exports.
	pub Unresolved_Assembly: usize,

	/// Unresolved edges from custom dialect operations.
	pub Unresolved_Custom: usize,
}
