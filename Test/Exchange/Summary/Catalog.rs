//! # Exchange::Test::Exchange::Summary::Catalog: catalog summary cases
//!
//! ## Contract
//!
//! - Declares `CatalogSummaryMatchesTheGeneratedFile` and
//!   `CatalogSummaryPinsTheCountsAndRows`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Catalog/CatalogSummaryMatchesTheGeneratedFile.rs"]
pub mod CatalogSummaryMatchesTheGeneratedFile;

#[path = "Catalog/CatalogSummaryPinsTheCountsAndRows.rs"]
pub mod CatalogSummaryPinsTheCountsAndRows;
