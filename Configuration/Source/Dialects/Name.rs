//! # LibraryExchange::Dialects::Name: dialect name for one Element
//!
//! ## Contract
//!
//! - `Fn(Element) -> String`: `<element-lowercase>.assembly`, the dialect an
//!   Element's `Element_Assembly!` declaration owns.
//!
//! ## Limits
//!
//! - Lowercases the Element name only.

/// The dialect name for one Element's assembly.
pub fn Fn(Element: &str) -> String {
	format!("{}.assembly", Element.to_lowercase())
}
