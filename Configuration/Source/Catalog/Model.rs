//! # LibraryExchange::Catalog::Model: the catalog's typed rows
//!
//! ## Contract
//!
//! - Declares `Capability_Row`, `Counts`, `Custom_Row`, `Element_Row` and
//!   `Summary`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own the rows.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Capability_Row;

pub mod Counts;

pub mod Custom_Row;

pub mod Element_Row;

pub mod Summary;
