//! # Exchange::Test::Exchange::Support::GenerationScratch: a scratch generation tree and registry rows
//!
//! ## Contract
//!
//! - `Fn(Tag) -> PathBuf`: writes a scratch tree with one Maintain assembly and
//!   returns its root.
//! - `Header`, `Owner`, `Generator`, `Overlap`: build typed
//!   `Store::Derived::Kind::Enum::GenerationRegistry` rows for tests that call
//!   `Generation::From_Rows`.
//!
//! ## Limits
//!
//! - Writes under the system temp directory; the caller removes the tree.

/// Write a scratch tree with one Maintain assembly.
pub(crate) fn Fn(Tag:&str) -> PathBuf {

	let Root = std::env::temp_dir()
		.join(format!("land-exchange-generation-{Tag}-{}", std::process::id()));

	let _ = std::fs::remove_dir_all(&Root);

	let Assembly = Root
		.join("Element")
		.join("Maintain")
		.join("Configuration")
		.join("Source")
		.join("Assembly.rs");

	std::fs::create_dir_all(Assembly.parent().expect("assembly parent"))
		.expect("create assembly scratch");

	std::fs::write(
		&Assembly,

		"Element_Assembly! { Name: \"Maintain\", Materials: [], Requires: [], Provides: [\"maintenance\"] }\n",
	)
	.expect("write assembly scratch");

	Root
}

/// The published header row carrying the ledger schema.
pub(crate) fn Header() -> Store::Derived::Row::Type {

	Row(
		"Header",

		vec![("Kind", Text("Header")), ("Schema", Text("Land.Generation/1"))],
	)
}

/// One published owner row.
pub(crate) fn Owner(
	Name:&str,

	Root:&str,

	Provides:&[&str],
) -> Store::Derived::Row::Type {

	Row(
		&format!("Owner/{Name}"),

		vec![
			("Kind", Text("Owner")),

			("Name", Text(Name)),

			("Root", Text(Root)),

			("Provides", List(Provides)),
		],
	)
}

/// One published generator row.
pub(crate) fn Generator(
	ID:&str,

	Owner:&str,

	Producer:&str,

	Source:&str,

	Status:&str,

	Outputs:&[&str],
) -> Store::Derived::Row::Type {

	Row(
		&format!("Generator/{ID}"),

		vec![
			("Kind", Text("Generator")),

			("ID", Text(ID)),

			("Owner", Text(Owner)),

			("Producer", Text(Producer)),

			("Source", Text(Source)),

			("Status", Text(Status)),

			("Outputs", List(Outputs)),
		],
	)
}

/// One published overlap row allowlisting a duplicate output path.
pub(crate) fn Overlap(Path:&str) -> Store::Derived::Row::Type {

	Row(
		&format!("Overlap/{Path}"),

		vec![("Kind", Text("Overlap")), ("Path", Text(Path))],
	)
}

fn Row(
	Key:&str,

	Columns:Vec<(&str, Store::Derived::Value::Enum)>,
) -> Store::Derived::Row::Type {

	Store::Derived::Row::Type {
		Kind:Store::Derived::Kind::Enum::GenerationRegistry,

		Key:Key.to_string(),

		Values:Columns
			.into_iter()
			.map(|(Name, Value)| {
				Store::Derived::Column::Type { Name:Name.to_string(), Value }
			})
			.collect(),

		Provenance:String::from("Test.GenerationScratch"),

		Source_Digest:String::new(),
	}
}

fn Text(Value:&str) -> Store::Derived::Value::Enum {

	Store::Derived::Value::Enum::Text(Value.to_string())
}

fn List(Values:&[&str]) -> Store::Derived::Value::Enum {

	Store::Derived::Value::Enum::TextList(
		Values.iter().map(|Each| (*Each).to_string()).collect(),
	)
}

use std::path::PathBuf;
