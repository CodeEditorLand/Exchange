//! # LibraryExchange::Dialects::CustomDialect: one custom dialect declaration
//!
//! ## Contract
//!
//! - `Struct`: one custom dialect declaration with its owning Element and
//!   source path (`Owner`, `Dialect`, `Payloads`, `Source`).
//!
//! ## Limits
//!
//! - A data shape only; `Custom::Fn` fills it.

/// One custom dialect declaration with its owning Element and source path.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Struct {

	/// Owning Element name, e.g. `Rest`.
	pub Owner:String,

	/// The declared dialect.
	pub Dialect:Dialect,

	/// Payload contracts declared by the optional `EXPORTS` constant.
	pub Payloads:Vec<crate::Declare::Contract::Payload::Struct>,

	/// The declaration site (`Export.rs` or `Export.ts`).
	pub Source:String,
}

use Composite::Vocabulary::Dialect::Dialect::Struct as Dialect;
