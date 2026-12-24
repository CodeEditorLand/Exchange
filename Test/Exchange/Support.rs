//! # Exchange::Test::Exchange::Support: shared Exchange fixtures
//!
//! ## Contract
//!
//! - Declares `GenerationScratch` and `Root`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Support/GenerationScratch.rs"]
pub mod GenerationScratch;

#[path = "Support/Root.rs"]
pub mod Root;
