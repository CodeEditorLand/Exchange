//! # Exchange::Test::Exchange::Resolve: resolution cases
//!
//! ## Contract
//!
//! - Declares `ResolveReportsTheHostRequires` and
//!   `ResolveSortsProvidersAndSkipsSelf`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Resolve/ResolveReportsTheHostRequires.rs"]
pub mod ResolveReportsTheHostRequires;

#[path = "Resolve/ResolveSortsProvidersAndSkipsSelf.rs"]
pub mod ResolveSortsProvidersAndSkipsSelf;
