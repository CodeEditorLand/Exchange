//! # LibraryExchange: Exchange Element crate root
//!
//! ## Contract
//!
//! - Declares the Exchange modules: `Assembly`, `Catalog`, `Declare`,
//!   `Generation`, `Project`, `Publish`, `Resolve` and `Scan`.
//! - `MUST` keep the Element free of any other Element import: the scanner
//!   reads each Element's `Assembly.rs` source with `syn`, never its crate.
//! - `Version:&str`: `CARGO_PKG_VERSION` of the Exchange crate.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each module owns its contract.
//!
//! Schema index: this file declares its children and the version constant.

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

/// The Exchange Element's Composite assembly.
pub mod Assembly;

/// Ingest the codebase into one nested atlas.
pub mod Atlas;

/// The Exchange catalog summary and its generated JSON.
pub mod Catalog;

/// Generated cross-check checks from the current codebase.
pub mod Checks;

/// Reverse-project a proposal feature into the codebase.
pub mod Recurse;

/// The parser tree and the dispatch.
pub mod CLI;

/// Parse one Element's `Element_Assembly!` declaration from source.
pub mod Declare;

/// The Element assembly dialect catalog.
pub mod Dialects;

/// The derived cross-Element generation catalog and its generated JSON.
pub mod Generation;

/// Project declarations into Element-agnostic export records.
pub mod Project;

/// Publish export records into the Knowledge store.
pub mod Publish;

/// Resolve `Requires` against `Provides` across export records.
pub mod Resolve;

/// Scan the Element tree for `Assembly.rs` declarations.
pub mod Scan;

/// Exchange Element version from `CARGO_PKG_VERSION`.
pub const Version:&str = env!("CARGO_PKG_VERSION");
