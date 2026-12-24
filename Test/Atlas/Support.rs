//! # Exchange::Test::Atlas::Support: shared Atlas fixtures
//!
//! ## Contract
//!
//! - Declares `Ingested` and `Root`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Support/Ingested.rs"]
pub mod Ingested;

#[path = "Support/Root.rs"]
pub mod Root;
