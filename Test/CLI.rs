//! # Exchange::Test::CLI: the verb surface parses
//!
//! ## Contract
//!
//! - Every verb parses under its PascalCase command spelling.
//! - A bare invocation yields no verb (the dispatcher runs `Summary`).
//! - A lowercase spelling is refused by clap.
//!
//! ## Limits
//!
//! - Parsing only; no verb runs and no store is written.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

use clap::Parser;
use Exchange::CLI::{Root::Struct, Verb::Enum};

#[test]
fn Every_Verb_Parses() {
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

#[test]
fn Bare_Invocation_Has_No_Verb() {
	let Parsed = Struct::try_parse_from(["Exchange"]).expect("bare");

	assert!(Parsed.Verb.is_none());
}

#[test]
fn A_Lowercase_Spelling_Is_Refused() {
	assert!(Struct::try_parse_from(["Exchange", "scan"]).is_err());
}

#[test]
fn Publish_Takes_Root_And_Store() {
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
