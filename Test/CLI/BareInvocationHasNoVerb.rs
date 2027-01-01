//! # Exchange::Test::CLI::BareInvocationHasNoVerb: a bare invocation yields no verb
//!
//! ## Contract
//!
//! - A bare invocation yields no verb (the dispatcher runs `Summary`).
//!
//! ## Limits
//!
//! - Parsing only; no verb runs and no store is written.

/// A bare invocation yields no verb.
#[test]
fn Fn() {

	assert!(
		CLIRootRow::try_parse_from(["Exchange"]).expect("bare").Verb.is_none()
	);
}

use clap::Parser;

use Exchange::CLI::Root::CLIRootRow;
