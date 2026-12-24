//! # Exchange::Test::Exchange::Project: projection cases
//!
//! ## Contract
//!
//! - Declares `MissingPayloadProjectsEmptyLists` and
//!   `ProjectProducesValidUniqueRecords`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Project/MissingPayloadProjectsEmptyLists.rs"]
pub mod MissingPayloadProjectsEmptyLists;

#[path = "Project/ProjectProducesValidUniqueRecords.rs"]
pub mod ProjectProducesValidUniqueRecords;
