//! # Exchange::Test::Atlas::AtlasIsOrderIndependentAndRoundTrips: order independence and round-trip
//!
//! ## Contract
//!
//! - A reversed node set MUST have the same digest and `Text`/`Parse` MUST
//!   round-trip.
//!
//! ## Limits
//!
//! - Uses the shared `Ingested` fixture; no filesystem walk of its own.

/// The atlas digest is order-independent and `Text`/`Parse` round-trip.
#[test]
fn Fn() {

	let First = crate::Support::Ingested::Fn();

	let Reversed = Model::New(First.Nodes.iter().cloned().rev().collect())
		.expect("reversed atlas");

	assert_eq!(First.Digest, Reversed.Digest);

	let Parsed = Model::Parse(&First.Text()).expect("parse atlas");

	assert_eq!(First, &Parsed);
}

use Composite::Structure::Atlas::Atlas::AtlasAtlas as Model;
