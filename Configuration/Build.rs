//! # Exchange::Build: emit the package version and build identity
//!
//! ## Contract
//!
//! - `main() -> Result<(), Box<dyn std::error::Error>>`: emits
//!   `CARGO_PKG_VERSION` from the manifest and the identity directives for this
//!   package.
//! - `MUST` derive the identity through `Identity::Emit::Fn`, so the watch list
//!   and the hashed list are the same list.
//!
//! ## Limits
//!
//! - Does not own the identity derivation; the `Identity` crate owns it.

fn main() -> Result<(), Box<dyn std::error::Error>> {

	Identity::Emit::Standard::Fn()?;

	Ok(())
}
