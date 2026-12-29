//! # Exchange::Test::Exchange::Summary::Generation: generation catalog cases
//!
//! ## Contract
//!
//! - Declares `GenerationAcceptsRegistryDeclaredOutputRoots`,
//!   `GenerationRefusesInvalidRegistryRows`,
//!   `GenerationSummaryValidatesTheRegistryAgainstTheScan`: the typed
//!   `Generation::Fn` summary is asserted directly, with no JSON artifact.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Generation/GenerationAcceptsRegistryDeclaredOutputRoots.rs"]
pub mod GenerationAcceptsRegistryDeclaredOutputRoots;

#[path = "Generation/GenerationRefusesInvalidRegistryRows.rs"]
pub mod GenerationRefusesInvalidRegistryRows;

#[path = "Generation/GenerationSummaryValidatesTheRegistryAgainstTheScan.rs"]
pub mod GenerationSummaryValidatesTheRegistryAgainstTheScan;
