//! # Exchange::Test::Exchange::Dialects: dialect catalog cases
//!
//! ## Contract
//!
//! - Declares `DialectsAreGeneratedAndValidated` and
//!   `EveryElementHasADialect`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Dialects/DialectsAreGeneratedAndValidated.rs"]
pub mod DialectsAreGeneratedAndValidated;

#[path = "Dialects/EveryElementHasADialect.rs"]
pub mod EveryElementHasADialect;
