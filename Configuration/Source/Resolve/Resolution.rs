//! # LibraryExchange::Resolve::Resolution: every edge and every miss
//!
//! ## Contract
//!
//! - `Struct`: every requirement edge (`Resolved`) and every miss
//!   (`Unresolved`).
//! - `Unresolved_Keys::Fn`: the distinct unresolved keys, sorted.
//!
//! ## Limits
//!
//! - A data shape only; `Fn` fills it.

pub mod Unresolved_Keys;

/// Every requirement edge and every miss.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Struct {

	/// Requirements with at least one provider.
	pub Resolved:Vec<Link>,

	/// Requirements with no provider, as `(Requirer, Key)`.
	pub Unresolved:Vec<(String, String)>,
}

use super::Link::Struct as Link;
