//! # LibraryExchange::Catalog::Layout::Inline: the inline layout marker
//!
//! ## Contract
//!
//! - `Struct`: marks one serialized value to use the catalog's inline layout.
//! - `Active::Fn`: whether the current serialized value uses the inline layout.
//!
//! ## Limits
//!
//! - A marker wrapper only; `ImplSerialize` owns the serialization.

pub(in crate::Catalog) mod Active;

mod Depth;

mod ImplSerialize;

/// Marks one serialized value to use the catalog's inline layout.
pub(in crate::Catalog) struct Struct<T>(pub(in crate::Catalog) T);
