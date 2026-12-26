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
		Struct::try_parse_from([
			"Exchange",

			"Publish",

			"--Root",

			"Land",

			"--Store",

			"Knowledge.redb",
		])
		.expect("publish flags")
		.Verb,

		Some(Enum::Publish { .. })
	));
}

use clap::Parser;

use Exchange::CLI::{Root::Struct, Verb::Enum};
