//! # LibraryExchange::Assembly: the Exchange Element's Composite assembly
//!
//! ## Contract
//!
//! - `Compositional::Element_Assembly!`: declares Exchange's five materials
//!   (`Catalog`, `Registry`, `Resolver`, `Projector`, `Verifier`), requires
//!   `filesystem` and provides `exchange`.
//! - `MUST` keep every material's Operation inside its Division.
//!
//! ## Limits
//!
//! - Declaration only: the macro records the assembly; it runs no resolution.

Compositional::Element_Assembly! {
	Name: "Exchange",

	Materials: [
		("Catalog", Formation, "Resolve", "exports", "catalog"),

		("Registry", Archive, "Index", "records", "index"),

		("Resolver", Formation, "Resolve", "requires", "providers"),

		("Projector", Notation, "Encode", "records", "views"),

		("Verifier", Evidence, "Verify", "records", "verdict")
	],

	Requires: ["filesystem"],

	Provides: ["exchange"],
}
