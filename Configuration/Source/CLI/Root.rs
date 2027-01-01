//! # CLI::Root: the parser that owns the verb
//!
//! ## Contract
//!
//! - `CLIRootRow`: the clap root parser named `Exchange` with one optional
//!   `CLI::Verb::CLIVerbEnum` subcommand.
//! - `MUST` an absent verb yield `None`; `CLI::Run::Fn` dispatches the declared
//!   default `Summary` verb for it.
//! - Refuses a global flag table: flags belong to the verb that reads them.
//!
//! ## Limits
//!
//! - Does not validate or dispatch the verb; `CLI::Run::Fn` owns dispatch.
//! - Does not define the verb set; `CLI::Verb::CLIVerbEnum` owns it.

/// The root parser: the program name and its one optional verb.
#[derive(Parser, Debug, Clone)]
#[command(
	name = "Exchange",
	version = crate::CLI::Version::Identity,
	about = "Exchange: the Element-agnostic export plane for Land"
)]
pub struct CLIRootRow {
	/// The verb to run, or none when the binary was started bare.
	#[command(subcommand)]
	pub Verb: Option<crate::CLI::Verb::CLIVerbEnum>,
}

/// Type alias expected by `Hosted::CLI_Main!`.
pub type Struct = CLIRootRow;

use clap::Parser;
