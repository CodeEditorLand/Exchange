//! # Exchange::Test::Recurse::Support: shared Recurse fixtures
//!
//! ## Contract
//!
//! - Declares `Current` and `Root`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Support/Current.rs"]
pub mod Current;

#[path = "Support/Root.rs"]
pub mod Root;
