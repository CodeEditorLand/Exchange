//! # Exchange::Test::Exchange::Declare: declaration parsing cases
//!
//! ## Contract
//!
//! - Declares `DeclareReadsAirAssembly`, `DeclareReadsCustomPayloads` and
//!   `InvalidPayloadDeclarationIsRefused`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod DeclareReadsAirAssembly;

pub mod DeclareReadsCustomPayloads;

pub mod InvalidPayloadDeclarationIsRefused;
