//! # Exchange::Test::Exchange::Summary::Catalog: catalog summary cases
//!
//! ## Contract
//!
//! - Declares `CatalogSummaryPinsTheCountsAndRows`: the typed `Catalog::Fn`
//!   summary is asserted directly, with no JSON artifact.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Catalog/CatalogSummaryPinsTheCountsAndRows.rs"]
pub mod CatalogSummaryPinsTheCountsAndRows;
