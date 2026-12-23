//! # CLI::Version: the identity this binary was built with
//!
//! ## Contract
//!
//! - `Identity`: the version string `--version` prints, from
//!   `LAND_BUILD_IDENTITY` when the build script emitted it, else
//!   `CARGO_PKG_VERSION` (`Hosted::Build_Version!`).
//! - `MUST` be a compile-time constant with no runtime read.
//!
//! ## Limits
//!
//! - Does not format the value; `clap` prints it after the program name.

Hosted::Build_Version!();
