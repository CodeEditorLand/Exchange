//! # Exchange::Test::CLI::PublishTakesRootAndStore: publish takes root and store
//!
//! ## Contract
//!
//! - `Publish` parses `--Root` and `--Store`.
//!
//! ## Limits
//!
//! - Parsing only; no verb runs and no store is written.

use clap::Parser;
use Exchange::CLI::Root::Struct;
use Exchange::CLI::Verb::Enum;

/// `Publish` parses `--Root` and `--Store`.
#[test]
fn Fn() {
	let Parsed = Struct::try_parse_from([
		"Exchange",
		"Publish",
		"--Root",
		"Land",
		"--Store",
		"Knowledge.redb",
	])
	.expect("publish flags");

	assert!(matches!(Parsed.Verb, Some(Enum::Publish { .. })));
}
