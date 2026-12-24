//! # LibraryExchange::Dialects::Operations: assembly dialect operations
//!
//! ## Contract
//!
//! - `Const: &[&str] = &["capability", "material"]`: the operations an assembly
//!   dialect declares.
//!
//! ## Limits
//!
//! - A constant list only.

/// The operations an assembly dialect declares.
pub const Const:&[&str] = &["capability", "material"];
