//! # Exchange::Test::CLI::PublishTakesRootAndStore: publish takes root and store
//!
//! ## Contract
//!
//! - `Publish` parses `--Root` and `--Store`.
//!
//! ## Limits
//!
//! - Parsing only; no verb runs and no store is written.

/// `Publish` parses `--Root` and `--Store`.
#[test]
fn Fn() {

	assert!(matches!(
		CLIRootRow::try_parse_from([
			"Exchange",

			"Publish",

			"--Root",

			"Land",

			"--Store",

			"Knowledge.redb",
		])
		.expect("publish flags")
		.Verb,

		Some(CLIVerbEnum::Publish { .. })
	));
}

use clap::Parser;

use Exchange::CLI::{Root::CLIRootRow, Verb::CLIVerbEnum};
