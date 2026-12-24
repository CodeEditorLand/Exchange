//! # LibraryExchange::Checks::Compatibility: dialect version checks
//!
//! ## Contract
//!
//! - Declares `Compatibility_Check`, `Dialect_Compatibility` and `Expected`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own the checks.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Compatibility_Check;

pub mod Dialect_Compatibility;

pub mod Expected;
