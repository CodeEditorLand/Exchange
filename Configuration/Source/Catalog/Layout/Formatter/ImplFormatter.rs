//! # LibraryExchange::Catalog::Layout::Formatter::ImplFormatter: the trait impl
//!
//! ## Contract
//!
//! - `impl Formatter for Struct`: switches every separator to the inline layout
//!   while `Inline::Active::Fn` is true.
//!
//! ## Limits
//!
//! - One trait impl; the methods cannot be split across files.

impl Formatter for Struct {
	fn begin_array<W:?Sized + std::io::Write>(
		&mut self,

		Writer:&mut W,
	) -> std::io::Result<()> {
		if Active::Fn() {
			Writer.write_all(b"[")
		} else {
			self.Pretty.begin_array(Writer)
		}
	}

	fn end_array<W:?Sized + std::io::Write>(
		&mut self,

		Writer:&mut W,
	) -> std::io::Result<()> {
		if Active::Fn() {
			Writer.write_all(b"]")
		} else {
			self.Pretty.end_array(Writer)
		}
	}

	fn begin_array_value<W:?Sized + std::io::Write>(
		&mut self,

		Writer:&mut W,

		First:bool,
	) -> std::io::Result<()> {
		if Active::Fn() {
			if First { Ok(()) } else { Writer.write_all(b", ") }
		} else {
			self.Pretty.begin_array_value(Writer, First)
		}
	}

	fn end_array_value<W:?Sized + std::io::Write>(
		&mut self,

		Writer:&mut W,
	) -> std::io::Result<()> {
		if Active::Fn() {
			Ok(())
		} else {
			self.Pretty.end_array_value(Writer)
		}
	}

	fn begin_object<W:?Sized + std::io::Write>(
		&mut self,

		Writer:&mut W,
	) -> std::io::Result<()> {
		if Active::Fn() {
			Writer.write_all(b"{")
		} else {
			self.Pretty.begin_object(Writer)
		}
	}

	fn end_object<W:?Sized + std::io::Write>(
		&mut self,

		Writer:&mut W,
	) -> std::io::Result<()> {
		if Active::Fn() {
			Writer.write_all(b"}")
		} else {
			self.Pretty.end_object(Writer)
		}
	}

	fn begin_object_key<W:?Sized + std::io::Write>(
		&mut self,

		Writer:&mut W,

		First:bool,
	) -> std::io::Result<()> {
		if Active::Fn() {
			if First { Ok(()) } else { Writer.write_all(b", ") }
		} else {
			self.Pretty.begin_object_key(Writer, First)
		}
	}

	fn end_object_key<W:?Sized + std::io::Write>(
		&mut self,

		Writer:&mut W,
	) -> std::io::Result<()> {
		if Active::Fn() {
			Ok(())
		} else {
			self.Pretty.end_object_key(Writer)
		}
	}

	fn begin_object_value<W:?Sized + std::io::Write>(
		&mut self,

		Writer:&mut W,
	) -> std::io::Result<()> {
		if Active::Fn() {
			Writer.write_all(b": ")
		} else {
			self.Pretty.begin_object_value(Writer)
		}
	}

	fn end_object_value<W:?Sized + std::io::Write>(
		&mut self,

		Writer:&mut W,
	) -> std::io::Result<()> {
		if Active::Fn() {
			Ok(())
		} else {
			self.Pretty.end_object_value(Writer)
		}
	}
}

use std::io::Write as _;

use serde_json::ser::Formatter;

use super::Struct;

use crate::Catalog::Layout::Inline::Active;
