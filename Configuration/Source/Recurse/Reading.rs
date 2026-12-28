//! # LibraryExchange::Recurse::Reading: one proposal's reading
//!
//! ## Contract
//!
//! - `Struct`: one proposal's reverse-projection reading (`Proposal`,
//!   `Placement`, `Reuse`, `Overlaps`, `Conflicts`, `Additions`, `Unresolved`,
//!   `Impact`, `Checks`, `Digest`).
//! - `Text::Fn`: the reading's canonical text.
//!
//! ## Limits
//!
//! - The reading itself is in memory with no lifecycle state; it is persisted
//!   only when a caller passes it to `Publish::Readings::Fn`.

pub mod Text;

/// One proposal's reverse-projection reading.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Struct {

	/// The proposal id.
	pub Proposal:String,

	/// The suggested promotion placement.
	pub Placement:String,

	/// Existing artifacts reused unchanged.
	pub Reuse:Vec<String>,

	/// Existing artifacts overlapped by a new proposal artifact.
	pub Overlaps:Vec<String>,

	/// Existing artifacts with the same key but a different definition.
	pub Conflicts:Vec<String>,

	/// Proposal artifacts not present in the current codebase.
	pub Additions:Vec<String>,

	/// Missing dialects, operations or required capabilities.
	pub Unresolved:Vec<String>,

	/// Existing exports/nodes impacted by the proposal.
	pub Impact:Vec<String>,

	/// The checks the proposal would generate.
	pub Checks:Vec<String>,

	/// SHA-256 over the reading text.
	pub Digest:String,
}
