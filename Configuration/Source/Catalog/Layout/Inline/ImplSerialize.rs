//! # LibraryExchange::Catalog::Layout::Inline::ImplSerialize: the trait impl
//!
//! ## Contract
//!
//! - `impl<T: Serialize> Serialize for Struct<T>`: raises the inline depth
//!   while the wrapped value serializes and restores it afterwards.
//!
//! ## Limits
//!
//! - One trait impl; the depth is restored even when serialization fails.

impl<T:Serialize> Serialize for Struct<T> {

	fn serialize<S>(&self, Serializer:S) -> Result<S::Ok, S::Error>
	where
		S: serde::Serializer, {
		super::Depth::Const.with(|Depth| Depth.set(Depth.get() + 1));

		let Outcome = self.0.serialize(Serializer);

		super::Depth::Const.with(|Depth| Depth.set(Depth.get() - 1));

		Outcome
	}
}

use serde::Serialize;

use super::Struct;
