//! # Exchange::Test::Proposals: every proposal file is read by Recurse
//!
//! ## Contract
//!
//! - `Recurse::Proposals::Fn` MUST read every `Proposal/*.proposal` file in id
//!   order and refuse duplicate ids.
//! - `Recurse::Read_All::Fn` MUST return one `Reading` per proposal; every
//!   reading MUST have a placement, a non-empty check list and a digest, and
//!   MUST cover the proposal id.
//! - The checked-in examples MUST include the guard, state-machine,
//!   mlir-component and store-family placements.
//!
//! ## Limits
//!
//! - Reads the checked-in `Element/Exchange/Proposal` directory; no store or
//!   lifecycle is exercised.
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

#[path = "Proposals/EveryProposalFileProducesAReading.rs"]
pub mod EveryProposalFileProducesAReading;

#[path = "Proposals/ExampleProposalReusesTheRestSchemaDialect.rs"]
pub mod ExampleProposalReusesTheRestSchemaDialect;

#[path = "Proposals/ProposalsAndReadingsPublishAndReadBack.rs"]
pub mod ProposalsAndReadingsPublishAndReadBack;

#[path = "Proposals/Support.rs"]
pub mod Support;
