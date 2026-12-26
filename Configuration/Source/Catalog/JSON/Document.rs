//! # LibraryExchange::Catalog::JSON::Document: the checked-in field order
//!
//! ## Contract
//!
//! - `Struct`: the catalog document with the checked-in `Catalog.json` field
//!   order.
//!
//! ## Limits
//!
//! - A serialization shape only; `Catalog::JSON::Fn` fills it.

/// The catalog document with the checked-in `Catalog.json` field order.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Struct<'a> {

	pub(super) schema:&'static str,

	pub(super) version:&'static str,

	pub(super) counts:&'a Counts,

	pub(super) unresolved_keys:Inline::Struct<&'a [String]>,

	pub(super) elements:&'a [Element_Row],

	pub(super) custom:&'a [Custom_Row],
}

use serde::Serialize;

use crate::Catalog::{
	Layout::Inline,
	Model::{
		Counts::Struct as Counts,
		Custom_Row::Struct as Custom_Row,
		Element_Row::Struct as Element_Row,
	},
};
