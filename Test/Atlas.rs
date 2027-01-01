//! # Exchange::Test::Atlas: the codebase ingested into one nested graph
//!
//! ## Contract
//!
//! - `Atlas::Fn` MUST walk the real tree into Directory/File/Declaration nodes,
//!   add the Exchange dialect/export catalog and `Land/Self`, and pass
//!   `Composite::Structure::Atlas::Atlas::AtlasAtlas::Check`.
//! - The atlas MUST contain Exchange's own sources (self-representation) and
//!   its catalog nodes.
//! - A reversed node set MUST have the same digest and `Text`/`Parse` MUST
//!   round-trip.
//!
//! ## Limits
//!
//! - Reads the real tree; node counts grow as files grow.
//! - Structural plus declaration-level only; no semantic per-Element graph yet.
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

#[path = "Atlas/AssemblyNodesResolveRequiresAgainstOtherElements.rs"]
pub mod AssemblyNodesResolveRequiresAgainstOtherElements;

#[path = "Atlas/AtlasIngestsTheTreeAndItself.rs"]
pub mod AtlasIngestsTheTreeAndItself;

#[path = "Atlas/AtlasIsOrderIndependentAndRoundTrips.rs"]
pub mod AtlasIsOrderIndependentAndRoundTrips;

#[path = "Atlas/Support.rs"]
pub mod Support;
