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

#[path = "Declare/DeclareReadsAirAssembly.rs"]
pub mod DeclareReadsAirAssembly;

#[path = "Declare/DeclareReadsCustomPayloads.rs"]
pub mod DeclareReadsCustomPayloads;

#[path = "Declare/InvalidPayloadDeclarationIsRefused.rs"]
pub mod InvalidPayloadDeclarationIsRefused;
