//! # CLI::Run: the one dispatcher
//!
//! ## Contract
//!
//! - `Fn(Verb: Option<Enum>) -> anyhow::Result<()>`: dispatch each parsed verb
//!   to the library module that owns it; `None` dispatches the declared default
//!   `Summary` verb.
//! - `MUST` cover every `CLI::Verb::Enum` variant with a named arm.
//! - Refuses a scan, projection, resolution or publish failure.
//!
//! ## Limits
//!
//! - Does not own verb behaviour; `Scan`, `Project`, `Resolve` and `Publish`
//!   own it.
//! - Prints human-readable lines; no JSON output yet.

use std::path::{Path, PathBuf};

use anyhow::{Result, anyhow};

use crate::CLI::Verb::Enum;

/// Dispatch one parsed verb.
pub fn Fn(Verb:Option<Enum>) -> Result<()> {
	match Verb {
		None | Some(Enum::Summary { Root: None }) => Summary(&Current()?),

		Some(Enum::Summary { Root: Some(Root) }) => Summary(&Root),

		Some(Enum::Scan { Root }) => Scan(&Root.unwrap_or(Current()?)),

		Some(Enum::Project { Root }) => Project(&Root.unwrap_or(Current()?)),

		Some(Enum::Dialects { Root }) => Dialects(&Root.unwrap_or(Current()?)),

		Some(Enum::Atlas { Root }) => Atlas(&Root.unwrap_or(Current()?)),

		Some(Enum::Recurse { Proposal, Root }) => {
			Recurse(Proposal.as_deref(), &Root.unwrap_or(Current()?))
		},

		Some(Enum::Resolve { Root }) => Resolve(&Root.unwrap_or(Current()?)),

		Some(Enum::Publish { Root, Store }) => {
			let Root = Root.unwrap_or(Current()?);

			Publish(&Root, Store)
		},
	}
}

/// The current directory, refused when unavailable.
fn Current() -> Result<PathBuf> {
	std::env::current_dir().map_err(|Error| anyhow!("{Error}"))
}

/// Scan and print each Element assembly.
fn Scan(Root:&Path) -> Result<()> {
	let Declarations = crate::Scan::Fn(Root).map_err(anyhow::Error::msg)?;

	for Each in &Declarations {
		println!(
			"{}: {} materials, requires=[{}], provides=[{}]",
			Each.Element,
			Each.Materials.len(),
			Each.Requires.join(", "),
			Each.Provides.join(", ")
		);
	}

	println!("{} declarations", Declarations.len());

	Ok(())
}

/// Scan, project and print the export counts.
fn Project(Root:&Path) -> Result<()> {
	let Declarations = crate::Scan::Fn(Root).map_err(anyhow::Error::msg)?;

	let Exports =
		crate::Project::Fn(&Declarations, Root).map_err(anyhow::Error::msg)?;

	let Capabilities =
		Exports.iter().filter(|Each| Each.Operation == "capability").count();

	let Materials =
		Exports.iter().filter(|Each| Each.Operation == "material").count();

	let Dialect_Operations =
		Exports.len().saturating_sub(Capabilities + Materials);

	println!(
		"{} exports ({} capabilities, {} materials, {} dialect operations)",
		Exports.len(),
		Capabilities,
		Materials,
		Dialect_Operations
	);

	Ok(())
}

/// Scan and print every Element dialect.
fn Dialects(Root:&Path) -> Result<()> {
	let Declarations = crate::Scan::Fn(Root).map_err(anyhow::Error::msg)?;

	let Dialects = crate::Dialects::All(&Declarations, Root)
		.map_err(anyhow::Error::msg)?;

	for Each in &Dialects {
		println!(
			"{}@{}: {}",
			Each.Name,
			Each.Version,
			Each.Operations.join(", ")
		);
	}

	println!("{} dialects", Dialects.len());

	Ok(())
}

/// Ingest the tree and print the atlas summary.
fn Atlas(Root:&Path) -> Result<()> {
	let Each = crate::Atlas::Fn(Root).map_err(anyhow::Error::msg)?;

	let Depth = Each
		.Nodes
		.iter()
		.filter_map(|Node| Each.Depth(&Node.ID))
		.max()
		.unwrap_or(0);

	println!(
		"{} nodes, max depth {Depth}, digest {}",
		Each.Count(),
		Each.Digest
	);

	Ok(())
}

/// Reverse-project one proposal file and print its placement reading.
fn Recurse(Proposal_Path:Option<&Path>, Root:&Path) -> Result<()> {
	if let Some(Proposal_Path) = Proposal_Path {
		let Text = Hosted::File::Read::Fn(Proposal_Path)
			.map_err(anyhow::Error::msg)?;

		let Proposal = Composite::Proposal::Proposal::Parse(&Text)
			.map_err(anyhow::Error::msg)?;

		let Reading =
			crate::Recurse::Fn(&Proposal, Root).map_err(anyhow::Error::msg)?;

		println!("{}", Reading.Text());

		return Ok(());
	}

	let Readings =
		crate::Recurse::Read_All(Root).map_err(anyhow::Error::msg)?;

	if Readings.is_empty() {
		println!("0 proposals");

		return Ok(());
	}

	for (Index, Reading) in Readings.iter().enumerate() {
		if Index > 0 {
			println!();
		}

		println!("{}", Reading.Text());
	}

	Ok(())
}

/// Scan, project, resolve and print every link and miss.
fn Resolve(Root:&Path) -> Result<()> {
	let Declarations = crate::Scan::Fn(Root).map_err(anyhow::Error::msg)?;

	let Exports =
		crate::Project::Fn(&Declarations, Root).map_err(anyhow::Error::msg)?;

	let Resolution = crate::Resolve::Fn(&Exports);

	for Link in &Resolution.Resolved {
		println!(
			"resolved: {} requires {} via {}",
			Link.Requirer,
			Link.Key,
			Link.Providers.join(", ")
		);
	}

	for (Requirer, Key) in &Resolution.Unresolved {
		println!("unresolved: {Requirer} requires {Key}");
	}

	println!(
		"{} resolved, {} unresolved, keys=[{}]",
		Resolution.Resolved.len(),
		Resolution.Unresolved.len(),
		Resolution.Unresolved_Keys().join(", ")
	);

	Ok(())
}

/// Scan, project and publish into the store.
fn Publish(Root:&Path, Store:Option<PathBuf>) -> Result<()> {
	let Declarations = crate::Scan::Fn(Root).map_err(anyhow::Error::msg)?;

	let Exports =
		crate::Project::Fn(&Declarations, Root).map_err(anyhow::Error::msg)?;

	let Dialects = crate::Dialects::All(&Declarations, Root)
		.map_err(anyhow::Error::msg)?;

	crate::Dialects::Check(&Exports, &Dialects).map_err(anyhow::Error::msg)?;

	let Store =
		Store.unwrap_or_else(|| Root.join("Target").join("Knowledge.redb"));

	let Dialect_Rows = crate::Publish::Dialects(&Store, &Dialects)
		.map_err(anyhow::Error::msg)?;

	let Written =
		crate::Publish::Fn(&Store, &Exports).map_err(anyhow::Error::msg)?;

	println!(
		"published {Dialect_Rows} dialects and {Written} exports to {}",
		Store.display()
	);

	Ok(())
}

/// Print the combined counts and unresolved keys.
fn Summary(Root:&Path) -> Result<()> {
	let Declarations = crate::Scan::Fn(Root).map_err(anyhow::Error::msg)?;

	let Exports =
		crate::Project::Fn(&Declarations, Root).map_err(anyhow::Error::msg)?;

	let Resolution = crate::Resolve::Fn(&Exports);

	println!("declarations: {}", Declarations.len());

	println!("exports: {}", Exports.len());

	println!(
		"unresolved: {} keys=[{}]",
		Resolution.Unresolved.len(),
		Resolution.Unresolved_Keys().join(", ")
	);

	Ok(())
}
