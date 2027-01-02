//! # LibraryExchange::Resolve::Resolution: every edge and every miss
//!
//! ## Contract
//!
//! - `ResolveResolution`: every requirement edge (`Resolved`) and every miss
//!   (`Unresolved`).
//! - `Unresolved_Keys::Fn`: the distinct unresolved keys, sorted.
//!
//! ## Limits
//!
//! - A data shape only; `Fn` fills it.

pub mod Unresolved_Keys;

/// Body of every requirement edge and every miss Container row.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ResolveResolution {
	/// Requirements with at least one provider.
	pub Resolved: Vec<LinkRow>,

	/// Requirements with no provider, as `(Requirer, Key)`.
	pub Unresolved: Vec<(String, String)>,
}

// Kind subject for every resolved requirement edge and every miss.
Carrier::Define_Container_Kind!(
	ResolutionKind,
	"ExchangeResolution",
	ResolveResolution,
	Columns = ["Resolved", "Unresolved"]
);

/// Canonical Container row for every resolved requirement edge and every miss.
pub type ResolutionRow = Carrier::ContainerSchema::Container<ResolutionKind>;

use super::Link::LinkRow;
