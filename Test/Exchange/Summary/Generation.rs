//! # Exchange::Test::Exchange::Summary::Generation: generation catalog cases
//!
//! ## Contract
//!
//! - Declares `GenerationRefusesInvalidRegistryRows`,
//!   `GenerationSummaryMatchesTheGeneratedFile` and
//!   `GenerationSummaryValidatesTheRegistryAgainstTheScan`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Generation/GenerationRefusesInvalidRegistryRows.rs"]
pub mod GenerationRefusesInvalidRegistryRows;

#[path = "Generation/GenerationSummaryMatchesTheGeneratedFile.rs"]
pub mod GenerationSummaryMatchesTheGeneratedFile;

#[path = "Generation/GenerationSummaryValidatesTheRegistryAgainstTheScan.rs"]
pub mod GenerationSummaryValidatesTheRegistryAgainstTheScan;
