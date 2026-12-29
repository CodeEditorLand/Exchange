//! # LibraryExchange::Generation::Artifact: the generation-registry rows store path
//!
//! ## Contract
//!
//! - Declares `Store`: the derived-knowledge store path that holds the
//!   published `DerivedGenerationRegistry` rows.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the child owns the path.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Store;
