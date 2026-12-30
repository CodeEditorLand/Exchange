//! # Exchange::Build: emit the package version and build identity
//!
//! ## Contract
//!
//! - `main() -> Result<(), Box<dyn std::error::Error>>`: emits
//!   `CARGO_PKG_VERSION` from the manifest and the identity directives for this
//!   package.
//! - `MUST` derive the identity through `Identity::Emit::Fn`, so the watch list
//!   and the hashed list are the same list.
//!
//! ## Limits
//!
//! - Does not own the identity derivation; the `Identity` crate owns it.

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

fn main() -> Result<(), Box<dyn std::error::Error>> {
	Identity::Emit::Standard::Fn()?;

	Ok(())
}
