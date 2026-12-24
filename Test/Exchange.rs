//! # Exchange::Test::Exchange: declaration scan, projection, resolution, publish and catalog summary
//!
//! ## Contract
//!
//! - `Declare::Fn` MUST read one `Element_Assembly!` declaration from source.
//! - `Scan::Fn` MUST return every Element assembly under the Land root.
//! - `Project::Fn` MUST produce unique, valid
//!   `Composite::Vocabulary::Export::Export::Struct` records for every
//!   capability and material.
//! - `Resolve::Fn` MUST report `clock`, `filesystem` and `socket` as the only
//!   unresolved keys.
//! - `Publish::Fn` MUST write the records to a scratch store and read them
//!   back.
//! - `Catalog::Fn` MUST summarize the real tree with the pinned counts, one row
//!   per Element assembly and one row per custom `EXPORTS` payload.
//! - `Catalog::Json::Fn` MUST equal the checked-in
//!   `Configuration/Generated/Catalog.json`.
//! - `Generation::Fn` MUST derive the generation catalog from
//!   `Element/Maintain/Model/Generation.json`, validate it against the Exchange
//!   assembly and custom-dialect scan and pin the owner, generator, output,
//!   status and dialect counts.
//! - `Generation::Json::Fn` MUST equal the checked-in
//!   `Configuration/Generated/Generation.json`.
//!
//! ## Limits
//!
//! - Reads the real Element tree; a new Element assembly changes the counts.
//! - The publish test uses a scratch store under the system temp directory.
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

#[path = "Exchange/Declare.rs"]
pub mod Declare;

#[path = "Exchange/Dialects.rs"]
pub mod Dialects;

#[path = "Exchange/Project.rs"]
pub mod Project;

#[path = "Exchange/Publish.rs"]
pub mod Publish;

#[path = "Exchange/Resolve.rs"]
pub mod Resolve;

#[path = "Exchange/Scan.rs"]
pub mod Scan;

#[path = "Exchange/Summary.rs"]
pub mod Summary;

#[path = "Exchange/Support.rs"]
pub mod Support;
