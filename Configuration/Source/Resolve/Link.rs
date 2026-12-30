//! # LibraryExchange::Resolve::Link: one resolved requirement edge
//!
//! ## Contract
//!
//! - `Struct`: one resolved requirement edge (`Requirer`, `Key`, `Providers`).
//!
//! ## Limits
//!
//! - A data shape only; `Fn` fills it.

/// One resolved requirement edge.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Struct {

	/// The export that requires the key.
	pub Requirer:String,

	/// The required key.
	pub Key:String,

	/// The exports that provide the key.
	pub Providers:Vec<String>,
}
