//! # LibraryExchange::Recurse::Classify: promotion placement classifier
//!
//! ## Contract
//!
//! - `Fn(&Proposal) -> String`: classifies the proposal into one promotion
//!   placement (`state-machine`, `mlir-component`, `store-family`,
//!   `mlir-guard`, `element`, `substrate` or `keep-local`).
//!
//! ## Limits
//!
//! - Reads the proposal node kinds, dialects, exports and ids only.

/// Classify the proposal into one promotion placement.
pub(super) fn Fn(Proposal:&Proposal) -> String {
	let Kinds:BBTreeSet<String> =
		Proposal.Nodes.iter().map(|Each| Each.Kind.to_lowercase()).collect();

	if Kinds.iter().any(|Each| {
		Each == "statemachine" || Each == "state" || Each == "transition"
	}) {
		return String::from("state-machine");
	}

	if Kinds.iter().any(|Each| {
		Each == "wiring"
			|| Each == "edge"
			|| Each == "graphnode"
			|| Each == "graphedge"
			|| Each == "invocation"
			|| Each == "binding"
			|| Each == "guard"
			|| Each == "capability"
	}) {
		return String::from("mlir-component");
	}

	if Kinds.iter().any(|Each| Each == "family" || Each == "storefamily") {
		return String::from("store-family");
	}

	if !Proposal.Dialects.is_empty() || !Proposal.Exports.is_empty() {
		return String::from("mlir-guard");
	}

	if Kinds.iter().any(|Each| Each == "element")
		|| Proposal
			.Nodes
			.iter()
			.any(|Each| Each.ID.starts_with("Land/Element/"))
	{
		return String::from("element");
	}

	if Kinds.iter().any(|Each| Each == "substrate")
		|| Proposal
			.Nodes
			.iter()
			.any(|Each| Each.ID.starts_with("Land/Substrate/"))
	{
		return String::from("substrate");
	}

	if Proposal.Nodes.is_empty() {
		return String::from("keep-local");
	}

	String::from("substrate")
}

use bbtree::unsync::BBTreeSet;
use Composite::Structure::Proposal::Proposal::ProposalProposal as Proposal;
