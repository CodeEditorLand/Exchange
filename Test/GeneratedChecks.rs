//! # Exchange::Test::GeneratedChecks: checks generated from the current codebase
//!
//! ## Contract
//!
//! - `Checks::Compatibility::Dialect_Compatibility::Fn` MUST produce four
//!   checks per scanned dialect (self, minor bump, patch bump, major bump), and
//!   every check's actual `Compatible_With` result MUST equal the independent
//!   expectation.
//! - `Checks::Conformance::Export_Conformance::Fn` MUST produce one check per
//!   projected export and every check MUST name a declared dialect and
//!   operation.
//! - `Checks::Conformance::Coverage::Fn` MUST pass for the real tree; every
//!   dialect and export is covered without hand-written per-item assertions.
//!
//! ## Limits
//!
//! - Reads the real Element tree; counts change when declarations change.
//! - Expected compatibility values are the documented version rule.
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

#[path = "GeneratedChecks/GeneratedCompatibilityChecksCoverEveryDialect.rs"]
pub mod GeneratedCompatibilityChecksCoverEveryDialect;

#[path = "GeneratedChecks/GeneratedConformanceChecksCoverEveryExport.rs"]
pub mod GeneratedConformanceChecksCoverEveryExport;

#[path = "GeneratedChecks/Support.rs"]
pub mod Support;
