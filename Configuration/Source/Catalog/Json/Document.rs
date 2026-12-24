//! # LibraryExchange::Catalog::Json::Document: the checked-in field order
//!
//! ## Contract
//!
//! - `Struct`: the catalog document with the checked-in `Catalog.json` field
//!   order.
//!
//! ## Limits
//!
//! - A serialization shape only; `Catalog::Json::Fn` fills it.

use serde::Serialize;

use crate::Catalog::Layout::Inline;
use crate::Catalog::Model::Counts::Struct as Counts;
use crate::Catalog::Model::Custom_Row::Struct as Custom_Row;
use crate::Catalog::Model::Element_Row::Struct as Element_Row;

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
