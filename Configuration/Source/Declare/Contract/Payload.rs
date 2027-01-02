//! # LibraryExchange::Declare::Contract::Payload: one operation payload
//!
//! ## Contract
//!
//! - `ContractPayload`: one operation's payload contract declared by an
//!   `EXPORTS` constant.
//!
//! ## Limits
//!
//! - A data shape only; `Declare::Exports::Fn` fills it.

/// Body of one operation's payload contract Container row declared by an
/// `EXPORTS` constant.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ContractPayload {
	/// Dialect operation this payload belongs to.
	pub Operation: String,

	/// Accepted input kinds.
	pub Inputs: Vec<String>,

	/// Emitted output kinds.
	pub Outputs: Vec<String>,

	/// Capabilities required from other owners.
	pub Requires: Vec<String>,

	/// Capabilities provided to other owners.
	pub Provides: Vec<String>,
}

// Kind subject for one operation's payload contract declared by an `EXPORTS`
// constant.
Carrier::Define_Container_Kind!(
	PayloadKind,
	"ExchangePayload",
	ContractPayload,
	Columns = ["Operation", "Inputs", "Outputs", "Requires", "Provides"]
);

/// Canonical Container row for one operation's payload contract declared by an
/// `EXPORTS` constant.
pub type PayloadRow = Carrier::ContainerSchema::Container<PayloadKind>;
