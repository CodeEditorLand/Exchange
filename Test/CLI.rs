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
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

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

#[path = "CLI/ALowercaseSpellingIsRefused.rs"]
pub mod ALowercaseSpellingIsRefused;

#[path = "CLI/BareInvocationHasNoVerb.rs"]
pub mod BareInvocationHasNoVerb;

#[path = "CLI/EveryVerbParses.rs"]
pub mod EveryVerbParses;

#[path = "CLI/PublishTakesRootAndStore.rs"]
pub mod PublishTakesRootAndStore;
