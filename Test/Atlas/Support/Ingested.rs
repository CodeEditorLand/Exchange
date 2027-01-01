//! # Exchange::Test::Atlas::Support::Ingested: the atlas built once for both tests
//!
//! ## Contract
//!
//! - `Fn() -> &'static Model`: builds `Atlas::Fn` for the real root once and
//!   shares it between both tests.
//!
//! ## Limits
//!
//! - Caches the first build; the tree is read once per test binary.

/// Build the atlas once for both tests.
pub(crate) fn Fn() -> &'static Model {
	static ATLAS: OnceLock<Model> = OnceLock::new();

	ATLAS.get_or_init(|| {
		Exchange::Atlas::Fn(&crate::Support::Root::Fn()).expect("atlas")
	})
}

use std::sync::OnceLock;

use Composite::Structure::Atlas::Atlas::AtlasAtlas as Model;
