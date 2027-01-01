//! # CLI::Run: the one dispatcher
//!
//! ## Contract
//!
//! - `Fn(Verb: Option<Enum>) -> anyhow::Result<()>`: dispatch each parsed verb
//!   to the library module that owns it; `None` dispatches the declared default
//!   `Summary` verb.
//! - `MUST` cover every `CLI::Verb::CLIVerbEnum` variant with a named arm.
//! - Refuses a scan, projection, resolution, publish, catalog or generation
//!   failure.
//!
//! ## Limits
//!
//! - Does not own verb behaviour; `Inspect::Scan::Fn`, `Inspect::Project::Fn`,
//!   `Inspect::Resolve::Fn`, `Artifact::Publish::Fn`, `Artifact::Catalog::Fn`
//!   and `Artifact::Generation::Fn` own it.
//! - Prints human-readable lines; every verb is read-only over the tree, and
//!   `Artifact::Catalog::Fn` and `Artifact::Generation::Fn` print the typed
//!   catalog and generation summaries without writing any JSON artifact.
//!
//! Schema index: this file holds `CLI::Run::Fn` and declares its children.

mod Artifact;

mod Current;

mod Inspect;

mod Summary;

/// Dispatch one parsed verb.
pub fn Fn(Verb:Option<CLIVerbEnum>) -> Result<()> {

	match Verb {
		None | Some(CLIVerbEnum::Summary { Root: None }) => {
			Summary::Fn(&Current::Fn()?)
		},

		Some(CLIVerbEnum::Summary { Root: Some(Root) }) => Summary::Fn(&Root),

		Some(CLIVerbEnum::Scan { Root }) => {
			Inspect::Scan::Fn(&Root.unwrap_or(Current::Fn()?))
		},

		Some(CLIVerbEnum::Project { Root }) => {
			Inspect::Project::Fn(&Root.unwrap_or(Current::Fn()?))
		},

		Some(CLIVerbEnum::Dialects { Root }) => {
			Inspect::Dialects::Fn(&Root.unwrap_or(Current::Fn()?))
		},

		Some(CLIVerbEnum::Atlas { Root }) => {
			Inspect::Atlas::Fn(&Root.unwrap_or(Current::Fn()?))
		},

		Some(CLIVerbEnum::Recurse { Proposal, Root }) => {
			Artifact::Recurse::Fn(
				Proposal.as_deref(),

				&Root.unwrap_or(Current::Fn()?),
			)
		},

		Some(CLIVerbEnum::Resolve { Root }) => {
			Inspect::Resolve::Fn(&Root.unwrap_or(Current::Fn()?))
		},

		Some(CLIVerbEnum::Publish { Root, Store }) => {
			let Root = Root.unwrap_or(Current::Fn()?);

			Artifact::Publish::Fn(&Root, Store)
		},

		Some(CLIVerbEnum::Catalog { Root }) => {
			Artifact::Catalog::Fn(&Root.unwrap_or(Current::Fn()?))
		},

		Some(CLIVerbEnum::Generation { Root }) => {
			Artifact::Generation::Fn(&Root.unwrap_or(Current::Fn()?))
		},
	}
}

use anyhow::Result;

use crate::CLI::Verb::CLIVerbEnum;
