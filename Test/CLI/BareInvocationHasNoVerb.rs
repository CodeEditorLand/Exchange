//! # Exchange::Test::CLI::BareInvocationHasNoVerb: a bare invocation yields no verb
//!
//! ## Contract
//!
//! - A bare invocation yields no verb (the dispatcher runs `Summary`).
//!
//! ## Limits
//!
//! - Parsing only; no verb runs and no store is written.

use clap::Parser;
use Exchange::CLI::Root::Struct;

/// A bare invocation yields no verb.
#[test]
fn Fn() {
	let Parsed = Struct::try_parse_from(["Exchange"]).expect("bare");

	assert!(Parsed.Verb.is_none());
}
