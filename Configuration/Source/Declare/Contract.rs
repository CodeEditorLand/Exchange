//! # LibraryExchange::Declare::Contract: the parsed declaration rows
//!
//! ## Contract
//!
//! - Declares `Declaration`, `Material` and `Payload`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own the rows.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Declaration;

pub mod Material;

pub mod Payload;
