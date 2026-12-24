//! # Exchange::Test::CLI::EveryVerbParses: every verb parses
//!
//! ## Contract
//!
//! - Every verb parses under its PascalCase command spelling.
//!
//! ## Limits
//!
//! - Parsing only; no verb runs and no store is written.

/// Every verb parses under its PascalCase command spelling.
#[test]
fn Fn() {
	for Verb in [
		"Scan",
		"Project",
		"Dialects",
		"Atlas",
		"Recurse",
		"Resolve",
		"Publish",
		"Catalog",
		"Generation",
		"Summary",
	] {
		let Parsed = Struct::try_parse_from(["Exchange", Verb])
			.unwrap_or_else(|Error| panic!("{Verb}: {Error}"));

		assert!(Parsed.Verb.is_some(), "{Verb} parsed");
	}
}

use clap::Parser;
use Exchange::CLI::Root::Struct;
