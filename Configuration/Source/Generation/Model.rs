//! # LibraryExchange::Generation::Model: the generation catalog's typed rows
//!
//! ## Contract
//!
//! - Declares `Counts`, `Generator_Row`, `Owner_Row` and `Summary`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own the rows.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Counts;

pub mod Generator_Row;

pub mod Owner_Row;

pub mod Summary;
