//! # CLI::Verb: every verb the binary understands
//!
//! ## Contract
//!
//! - `Enum`: the closed set of Exchange verbs, one variant per command spelling
//!   (`Scan`, `Project`, `Dialects`, `Atlas`, `Recurse`, `Resolve`, `Publish`,
//!   `Catalog`, `Generation`, `Summary`).
//! - `MUST` write out every command spelling with `#[command(name = "...")]`.
//! - `MUST` match this enum exhaustively in `CLI::Run::Fn`.
//! - Refuses a lowercase or derived command spelling when clap parses the
//!   command line.
//!
//! ## Limits
//!
//! - Does not dispatch or implement a verb; `CLI::Run::Fn` matches this enum
//!   and the library modules own the work.

/// The Exchange verbs, one command seam at a time.
#[derive(Subcommand, Debug, Clone)]
pub enum Enum {

	/// List every Element assembly found under the root
	#[command(name = "Scan")]
	Scan {
		/// Land root (defaults to the current directory)
		#[arg(long = "Root", alias = "root")]
		Root:Option<PathBuf>,
	},

	/// Project every assembly into export records
	#[command(name = "Project")]
	Project {
		/// Land root (defaults to the current directory)
		#[arg(long = "Root", alias = "root")]
		Root:Option<PathBuf>,
	},

	/// List every Element assembly dialect and its operations
	#[command(name = "Dialects")]
	Dialects {
		/// Land root (defaults to the current directory)
		#[arg(long = "Root", alias = "root")]
		Root:Option<PathBuf>,
	},

	/// Ingest the whole codebase into the nested atlas
	#[command(name = "Atlas")]
	Atlas {
		/// Land root (defaults to the current directory)
		#[arg(long = "Root", alias = "root")]
		Root:Option<PathBuf>,
	},

	/// Reverse-project a proposal feature into the codebase
	#[command(name = "Recurse")]
	Recurse {
		/// Proposal file path
		#[arg(long = "Proposal", alias = "proposal")]
		Proposal:Option<PathBuf>,

		/// Land root (defaults to the current directory)
		#[arg(long = "Root", alias = "root")]
		Root:Option<PathBuf>,
	},

	/// Resolve Requires against Provides across every export
	#[command(name = "Resolve")]
	Resolve {
		/// Land root (defaults to the current directory)
		#[arg(long = "Root", alias = "root")]
		Root:Option<PathBuf>,
	},

	/// Scan, project and publish export records into the Knowledge store
	#[command(name = "Publish")]
	Publish {
		/// Land root (defaults to the current directory)
		#[arg(long = "Root", alias = "root")]
		Root:Option<PathBuf>,

		/// Knowledge store path (defaults to <Root>/Target/Knowledge.redb)
		#[arg(long = "Store", alias = "store")]
		Store:Option<PathBuf>,
	},

	/// Write the catalog summary to Configuration/Generated/Catalog.json
	#[command(name = "Catalog")]
	Catalog {
		/// Land root (defaults to the current directory)
		#[arg(long = "Root", alias = "root")]
		Root:Option<PathBuf>,
	},

	/// Write the derived generation catalog to
	/// Configuration/Generated/Generation.json
	#[command(name = "Generation")]
	Generation {
		/// Land root (defaults to the current directory)
		#[arg(long = "Root", alias = "root")]
		Root:Option<PathBuf>,
	},

	/// Print the combined counts and unresolved keys
	#[command(name = "Summary")]
	Summary {
		/// Land root (defaults to the current directory)
		#[arg(long = "Root", alias = "root")]
		Root:Option<PathBuf>,
	},
}

use std::path::PathBuf;

use clap::Subcommand;
