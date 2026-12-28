//! # Exchange::Test::Exchange::Declare::InvalidPayloadDeclarationIsRefused: malformed payloads are refused
//!
//! ## Contract
//!
//! - `Declare::Exports::Fn` MUST refuse a malformed `EXPORTS` record.
//! - `Dialects::Custom::Fn` MUST refuse an `EXPORTS` operation outside its
//!   dialect.
//!
//! ## Limits
//!
//! - Writes a scratch tree under the system temp directory and removes it.

/// A malformed payload declaration or an out-of-dialect operation is refused.
#[test]
fn Fn() {

	let Base = std::env::temp_dir()
		.join(format!("land-exchange-invalid-{}", std::process::id()));

	let _ = std::fs::remove_dir_all(&Base);

	let Rust = Base
		.join("Element")
		.join("Fake")
		.join("Configuration")
		.join("Source")
		.join("Export.rs");

	std::fs::create_dir_all(Rust.parent().expect("Rust parent"))
		.expect("create Rust scratch");

	std::fs::write(
		&Rust,

		"pub const DIALECT:&str = \"fake.dialect@0.1|alpha\";\npub const EXPORTS:&str = \"alpha|a|b\";\n",
	)
	.expect("write Rust scratch");

	let Error = Declare::Exports::Fn(&Rust)
		.expect_err("malformed Rust payload is refused");

	assert!(Error.contains("five fields"), "unexpected error: {Error}");

	let Ts =
		Base.join("Element").join("FakeTs").join("Source").join("Export.ts");

	std::fs::create_dir_all(Ts.parent().expect("TS parent"))
		.expect("create TS scratch");

	std::fs::write(
		&Ts,

		"export const DIALECT = \"fake.ts@0.1|alpha\";\nexport const EXPORTS = \"alpha|a|b|c|d|e\";\n",
	)
	.expect("write TS scratch");

	assert!(
		Declare::Exports::Fn(&Ts).is_err(),

		"malformed TS payload is refused"
	);

	let Unknown_Root = Base.join("UnknownRoot");

	let Unknown = Unknown_Root
		.join("Element")
		.join("Unknown")
		.join("Configuration")
		.join("Source")
		.join("Export.rs");

	std::fs::create_dir_all(Unknown.parent().expect("Unknown parent"))
		.expect("create Unknown scratch");

	std::fs::write(
		&Unknown,

		"pub const DIALECT:&str = \"fake.unknown@0.1|alpha\";\npub const EXPORTS:&str = \"beta|a|b|clock|fake-beta\";\n",
	)
	.expect("write Unknown scratch");

	let Error = Dialects::Custom::Fn(&Unknown_Root)
		.expect_err("unknown payload operation is refused");

	assert!(Error.contains("outside dialect"), "unexpected error: {Error}");

	let _ = std::fs::remove_dir_all(&Base);
}

use Exchange::{Declare, Dialects};
