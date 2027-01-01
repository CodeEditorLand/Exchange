//! # Exchange::Test::CLI::ALowercaseSpellingIsRefused: a lowercase spelling is refused
//!
//! ## Contract
//!
//! - A lowercase spelling is refused by clap.
//!
//! ## Limits
//!
//! - Parsing only; no verb runs and no store is written.

/// A lowercase spelling is refused by clap.
#[test]
fn Fn() {

	assert!(CLIRootRow::try_parse_from(["Exchange", "scan"]).is_err());
}

use clap::Parser;

use Exchange::CLI::Root::CLIRootRow;
