//! # CLI: the parser tree and the dispatch
//!
//! ## Contract
//!
//! - Declares the `Exchange` parser (`Root`, `Verb`, `Run`, `Version`).
//! - `MUST` write out every command and long flag explicitly; the parser is the
//!   single definition of each command surface.
//! - `MUST NOT` re-export a child: a caller names the leaf (`CLI::Run::Fn`,
//!   `CLI::Verb::CLIVerbEnum`).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `Root` owns its clap parser,
//!   `Verb` its verb enum and `Run` its dispatcher.

/// The `Exchange` parser root.
pub mod Root;

/// The `Exchange` dispatcher.
pub mod Run;

/// The `Exchange` verb enum.
pub mod Verb;

/// The identity the binary was built with.
pub mod Version;
