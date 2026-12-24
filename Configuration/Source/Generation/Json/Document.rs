//! # LibraryExchange::Generation::Json::Document: the checked-in field order
//!
//! ## Contract
//!
//! - `Struct`: the generation document with the checked-in `Generation.json`
//!   field order.
//!
//! ## Limits
//!
//! - A serialization shape only; `Generation::Json::Fn` fills it.

/// The generation document with the checked-in `Generation.json` field order.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Struct<'a> {
	pub(super) schema:&'static str,

	pub(super) version:&'static str,

	pub(super) counts:&'a Counts,

	#[serde(serialize_with = "crate::Catalog::Layout::Inline_Rows::Fn")]
	pub(super) owners:&'a [Owner_Row],

	#[serde(serialize_with = "crate::Catalog::Layout::Inline_Rows::Fn")]
	pub(super) generators:&'a [Generator_Row],
}

use serde::Serialize;

use crate::Generation::Model::Counts::Struct as Counts;
use crate::Generation::Model::Generator_Row::Struct as Generator_Row;
use crate::Generation::Model::Owner_Row::Struct as Owner_Row;
