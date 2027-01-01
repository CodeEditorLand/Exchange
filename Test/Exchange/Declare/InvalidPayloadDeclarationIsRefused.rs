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

	let Base = TestSupport::Scratch::Dir::Fn("land-exchange-invalid", "tree");

	let Rust = TestSupport::Scratch::Write::Fn(
		&Base,

		"Element/Fake/Configuration/Source/Export.rs",

		"pub const DIALECT:&str = \"fake.dialect@0.1|alpha\";\npub const EXPORTS:&str = \"alpha|a|b\";\n",
	);

	let Error = Declare::Exports::Fn(&Rust)
		.expect_err("malformed Rust payload is refused");

	assert!(Error.contains("five fields"), "unexpected error: {Error}");

	let Ts = TestSupport::Scratch::Write::Fn(
		&Base,

		"Element/FakeTs/Source/Export.ts",

		"export const DIALECT = \"fake.ts@0.1|alpha\";\nexport const EXPORTS = \"alpha|a|b|c|d|e\";\n",
	);

	assert!(
		Declare::Exports::Fn(&Ts).is_err(),

		"malformed TS payload is refused"
	);

	let Unknown_Root = Base.join("UnknownRoot");

	TestSupport::Scratch::Write::Fn(
		&Unknown_Root,

		"Element/Unknown/Configuration/Source/Export.rs",

		"pub const DIALECT:&str = \"fake.unknown@0.1|alpha\";\npub const EXPORTS:&str = \"beta|a|b|clock|fake-beta\";\n",
	);

	let Error = Dialects::Custom::Fn(&Unknown_Root)
		.expect_err("unknown payload operation is refused");

	assert!(Error.contains("outside dialect"), "unexpected error: {Error}");

	TestSupport::Scratch::Clean::Fn(&Base);
}

use Exchange::{Declare, Dialects};
