//! # Exchange::Test::Recurse: reverse-projecting proposals into the codebase
//!
//! ## Contract
//!
//! - Reusing existing dialects/exports/Atlas nodes MUST report `Reuse`, not
//!   `Additions`, and MUST report no conflicts.
//! - A same-name dialect with a different definition MUST report `Conflict`; a
//!   new export reusing an existing dialect/operation under another id MUST
//!   report `Overlap`.
//! - A proposal export with an unresolved requirement MUST report it; new
//!   state-machine/wiring/family nodes MUST classify the placement accordingly.
//!
//! ## Limits
//!
//! - Reads the real tree's catalog, exports, Store families and Element Atlas
//!   nodes; no full file Atlas scan and no persistence.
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

#[path = "Recurse/ConflictingDialectIsReported.rs"]
pub mod ConflictingDialectIsReported;

#[path = "Recurse/ExistingAtlasNodeIsReusedAndClassified.rs"]
pub mod ExistingAtlasNodeIsReusedAndClassified;

#[path = "Recurse/NewExportWithUnresolvedRequirementIsReported.rs"]
pub mod NewExportWithUnresolvedRequirementIsReported;

#[path = "Recurse/NewNodeWithMissingParentIsReported.rs"]
pub mod NewNodeWithMissingParentIsReported;

#[path = "Recurse/SelfProvidedRequirementIsUnresolved.rs"]
pub mod SelfProvidedRequirementIsUnresolved;

#[path = "Recurse/NewWiringNodeIsClassifiedAsComponent.rs"]
pub mod NewWiringNodeIsClassifiedAsComponent;

#[path = "Recurse/ReusingExistingArtifactsReportsReuse.rs"]
pub mod ReusingExistingArtifactsReportsReuse;

#[path = "Recurse/StoreFamilyNodeIsReusedAndClassified.rs"]
pub mod StoreFamilyNodeIsReusedAndClassified;

#[path = "Recurse/Support.rs"]
pub mod Support;
