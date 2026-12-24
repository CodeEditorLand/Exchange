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

pub mod GenerationRefusesInvalidRegistryRows;

pub mod GenerationSummaryMatchesTheGeneratedFile;

pub mod GenerationSummaryValidatesTheRegistryAgainstTheScan;
