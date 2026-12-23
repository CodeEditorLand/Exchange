//! # Exchange::Test::Exchange: declaration scan, projection, resolution, publish and catalog summary
//!
//! ## Contract
//!
//! - `Declare::Fn` MUST read one `Element_Assembly!` declaration from source.
//! - `Scan::Fn` MUST return every Element assembly under the Land root.
//! - `Project::Fn` MUST produce unique, valid `Composite::Export` records for
//!   every capability and material.
//! - `Resolve::Fn` MUST report `clock`, `filesystem` and `socket` as the only
//!   unresolved keys.
//! - `Publish::Fn` MUST write the records to a scratch store and read them
//!   back.
//! - `Catalog::Fn` MUST summarize the real tree with the pinned counts, one row
//!   per Element assembly and one row per custom `EXPORTS` payload.
//! - `Catalog::Json` MUST equal the checked-in
//!   `Configuration/Generated/Catalog.json`.
//! - `Generation::Fn` MUST derive the generation catalog from
//!   `Element/Maintain/Model/Generation.json`, validate it against the Exchange
//!   assembly and custom-dialect scan and pin the owner, generator, output,
//!   status and dialect counts.
//! - `Generation::Json` MUST equal the checked-in
//!   `Configuration/Generated/Generation.json`.
//!
//! ## Limits
//!
//! - Reads the real Element tree; a new Element assembly changes the counts.
//! - The publish test uses a scratch store under the system temp directory.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

use std::{
	collections::BTreeSet,
	path::{Path, PathBuf},
};

use Exchange::{
	Catalog,
	Declare,
	Dialects,
	Generation,
	Project,
	Publish,
	Resolve,
	Scan,
};

/// The Land workspace root from the Element's manifest directory.
fn Root() -> PathBuf { Path::new(env!("CARGO_MANIFEST_DIR")).join("../..") }

#[test]
fn Declare_Reads_Air_Assembly() {
	let Path = Root()
		.join("Element")
		.join("Air")
		.join("Configuration")
		.join("Source")
		.join("Assembly.rs");

	let Declaration = Declare::Fn(&Path).expect("Air declaration");

	assert_eq!(Declaration.Element, "Air");

	assert_eq!(Declaration.Materials.len(), 8);

	assert_eq!(Declaration.Requires, vec!["clock", "socket"]);

	assert_eq!(Declaration.Provides, vec!["daemon"]);
}

#[test]
fn Scan_Reads_All_Element_Assemblies() {
	let Declarations = Scan::Fn(&Root()).expect("scan");

	assert_eq!(Declarations.len(), 12);

	for Name in ["Air", "Cache", "Exchange", "Mist", "Rest", "Vine"] {
		assert!(
			Declarations.iter().any(|Each| Each.Element == Name),
			"Element `{Name}` is scanned"
		);
	}
}

#[test]
fn Catalog_Summary_Matches_The_Generated_File() {
	let Summary = Catalog::Fn(&Root()).expect("catalog summary");

	let Expected = Catalog::Json(&Summary);

	let At = Root()
		.join("Element")
		.join("Exchange")
		.join("Configuration")
		.join("Generated")
		.join("Catalog.json");

	let Actual = std::fs::read_to_string(&At)
		.expect("generated Catalog.json is readable");

	assert_eq!(
		Actual,
		Expected,
		"{} is stale; run `Exchange Catalog --Root <Land>`",
		At.display()
	);

	let Parsed = Hosted::JSON::Parse::Fn(&Actual).expect("catalog JSON parses");

	assert_eq!(Parsed["schema"].as_str(), Some("Exchange/Catalog"));

	assert_eq!(Parsed["counts"]["assemblies"].as_u64(), Some(12));

	assert_eq!(Parsed["counts"]["materials"].as_u64(), Some(79));

	assert_eq!(Parsed["counts"]["exports"].as_u64(), Some(110));
}

#[test]
fn Catalog_Summary_Pins_The_Counts_And_Rows() {
	let Summary = Catalog::Fn(&Root()).expect("catalog summary");

	let Counts = &Summary.Counts;

	assert_eq!(Counts.Assemblies, 12);

	assert_eq!(Counts.Dialects, 19);

	assert_eq!(Counts.Capabilities, 13);

	assert_eq!(Counts.Materials, 79);

	assert_eq!(Counts.Assembly_Exports, 92);

	assert_eq!(Counts.Custom_Dialects, 7);

	assert_eq!(Counts.Custom_Operations, 18);

	assert_eq!(Counts.Exports, 110);

	assert_eq!(Counts.Unresolved, 35);

	assert_eq!(Counts.Unresolved_Assembly, 17);

	assert_eq!(Counts.Unresolved_Custom, 18);

	assert_eq!(Summary.Unresolved_Keys, vec!["clock", "filesystem", "socket"]);

	assert_eq!(Summary.Elements.len(), 12);

	assert_eq!(
		Summary
			.Elements
			.iter()
			.map(|Each| Each.Capabilities.len())
			.sum::<usize>(),
		13
	);

	assert_eq!(
		Summary.Elements.iter().map(|Each| Each.Materials.len()).sum::<usize>(),
		79
	);

	let Rest = Summary
		.Elements
		.iter()
		.find(|Each| Each.Element == "Rest")
		.expect("Rest row");

	assert_eq!(Rest.Dialect, "rest.assembly");

	assert_eq!(Rest.Source, "Element/Rest/Configuration/Source/Assembly.rs");

	assert_eq!(Rest.Requires, vec!["filesystem"]);

	assert_eq!(Rest.Capabilities.len(), 1);

	assert_eq!(Rest.Capabilities[0].Key, "transform");

	assert_eq!(Rest.Capabilities[0].Requires, vec!["filesystem"]);

	assert!(
		Rest.Materials.iter().any(|Each| {
			Each.Name == "Compiler"
				&& Each.Division == "Notation"
				&& Each.Operation == "Convert"
				&& Each.Input == "source"
				&& Each.Output == "output"
		}),
		"Rest's Compiler material is a row"
	);

	assert_eq!(Summary.Custom.len(), 7);

	assert_eq!(
		Summary.Custom.iter().map(|Each| Each.Exports.len()).sum::<usize>(),
		18
	);

	let Schema = Summary
		.Custom
		.iter()
		.find(|Each| Each.Dialect == "rest.schema")
		.expect("rest.schema row");

	assert_eq!(Schema.Owner, "Rest");

	assert_eq!(Schema.Version, "0.1");

	assert_eq!(Schema.Source, "Element/Rest/Configuration/Source/Export.rs");

	assert_eq!(Schema.Operations, vec!["schema", "protocol"]);

	assert_eq!(Schema.Exports.len(), 2);

	assert_eq!(Schema.Exports[0].Operation, "schema");

	assert_eq!(Schema.Exports[0].Inputs, vec!["rest.request"]);

	assert_eq!(Schema.Exports[0].Outputs, vec!["rest.schema"]);

	assert_eq!(Schema.Exports[0].Requires, vec!["filesystem"]);

	assert_eq!(Schema.Exports[0].Provides, vec!["rest-schema"]);

	let Cocoon = Summary
		.Custom
		.iter()
		.find(|Each| Each.Dialect == "cocoon.ext-host")
		.expect("cocoon.ext-host row");

	assert_eq!(Cocoon.Owner, "Cocoon");

	assert_eq!(Cocoon.Exports.len(), 3);

	assert_eq!(Cocoon.Exports[0].Operation, "protocol");

	assert_eq!(Cocoon.Exports[0].Provides, vec!["cocoon-protocol"]);
}

#[test]
fn Project_Produces_Valid_Unique_Records() {
	let Declarations = Scan::Fn(&Root()).expect("scan");

	let Exports = Project::Fn(&Declarations, &Root()).expect("project");

	let Capabilities =
		Exports.iter().filter(|Each| Each.Operation == "capability").count();

	let Materials =
		Exports.iter().filter(|Each| Each.Operation == "material").count();

	assert_eq!(Capabilities, 13);

	assert_eq!(Materials, 79);

	assert_eq!(Exports.len(), 110);

	let Assembly_Exports = Capabilities + Materials;

	assert_eq!(Assembly_Exports, 92);

	let Dialect_Operations = Exports.len().saturating_sub(Assembly_Exports);

	assert_eq!(Dialect_Operations, 18);

	let mut Seen:BTreeSet<String> = BTreeSet::new();

	for Each in &Exports {
		Each.Check().expect("projected export checks");

		assert!(Seen.insert(Each.ID.clone()), "duplicate id `{}`", Each.ID);
	}

	let Rest = Exports
		.iter()
		.find(|Each| Each.ID == "Rest/transform")
		.expect("Rest capability");

	assert_eq!(Rest.Requires, vec!["filesystem"]);

	assert_eq!(Rest.Provides, vec!["transform"]);

	assert_eq!(Rest.Dialect, "rest.assembly");

	assert_eq!(Rest.Operation, "capability");

	let Schema = Exports
		.iter()
		.find(|Each| Each.ID == "Rest/schema")
		.expect("Rest schema operation");

	assert_eq!(Schema.Dialect, "rest.schema");

	assert_eq!(Schema.Operation, "schema");

	assert_eq!(Schema.Schema, "Composite/Dialect");

	assert_eq!(Schema.Inputs, vec!["rest.request"]);

	assert_eq!(Schema.Outputs, vec!["rest.schema"]);

	assert_eq!(Schema.Requires, vec!["filesystem"]);

	assert_eq!(Schema.Provides, vec!["rest-schema"]);

	let Water = Exports
		.iter()
		.find(|Each| Each.ID == "Water/route")
		.expect("Water route operation");

	assert_eq!(Water.Dialect, "water.parity");

	assert_eq!(Water.Operation, "route");

	let Cocoon = Exports
		.iter()
		.find(|Each| Each.ID == "Cocoon/protocol")
		.expect("Cocoon protocol operation");

	assert_eq!(Cocoon.Dialect, "cocoon.ext-host");

	assert_eq!(Cocoon.Inputs, vec!["cocoon.protocol"]);

	assert_eq!(Cocoon.Outputs, vec!["cocoon.protocol"]);

	assert_eq!(Cocoon.Requires, vec!["socket"]);

	assert_eq!(Cocoon.Provides, vec!["cocoon-protocol"]);

	for ID in [
		"Rest/schema",
		"Common/contract",
		"Water/route",
		"Cocoon/protocol",
		"Sky/channel",
		"Wind/route",
		"Worker/telemetry",
	] {
		let Each = Exports
			.iter()
			.find(|Each| Each.ID == ID)
			.unwrap_or_else(|| panic!("custom operation `{ID}` is projected"));

		assert!(!Each.Inputs.is_empty(), "`{ID}` declares inputs");

		assert!(!Each.Outputs.is_empty(), "`{ID}` declares outputs");

		assert!(!Each.Requires.is_empty(), "`{ID}` declares requires");

		assert!(!Each.Provides.is_empty(), "`{ID}` declares provides");
	}
}

#[test]
fn Dialects_Are_Generated_And_Validated() {
	let Declarations = Scan::Fn(&Root()).expect("scan");

	let Assembly = Dialects::Fn(&Declarations);

	assert_eq!(Assembly.len(), 12);

	let Catalog =
		Dialects::All(&Declarations, &Root()).expect("dialect catalog");

	assert_eq!(Catalog.len(), 19);

	assert!(
		Catalog
			.iter()
			.any(|Each| Each.Name == "rest.schema" && Each.Has("schema"))
	);

	assert!(
		Catalog
			.iter()
			.any(|Each| Each.Name == "common.contract" && Each.Has("dto"))
	);

	for Name in [
		"cocoon.ext-host",
		"sky.workbench",
		"water.parity",
		"wind.ui",
		"worker.task",
	] {
		assert!(
			Catalog.iter().any(|Each| Each.Name == Name),
			"custom dialect `{Name}` is catalogued"
		);
	}

	let Rest = Catalog
		.iter()
		.find(|Each| Each.Name == "rest.assembly")
		.expect("Rest dialect");

	assert_eq!(Rest.Version, "0.1");

	assert!(Rest.Has("capability"));

	assert!(Rest.Has("material"));

	let Exports = Project::Fn(&Declarations, &Root()).expect("project");

	Dialects::Check(&Exports, &Catalog).expect("exports conform");

	let mut Unknown_Dialect = Exports[0].clone();

	Unknown_Dialect.Dialect = String::from("unknown.assembly");

	assert!(Dialects::Check(&[Unknown_Dialect], &Catalog).is_err());

	let mut Unknown_Operation = Exports[0].clone();

	Unknown_Operation.Operation = String::from("widget");

	assert!(Dialects::Check(&[Unknown_Operation], &Catalog).is_err());
}

#[test]
fn Declare_Reads_Custom_Payloads() {
	let Root = Root();

	let Rest = Declare::Exports(
		&Root
			.join("Element")
			.join("Rest")
			.join("Configuration")
			.join("Source")
			.join("Export.rs"),
	)
	.expect("Rest payloads");

	assert_eq!(Rest.len(), 2);

	assert_eq!(Rest[0].Operation, "schema");

	assert_eq!(Rest[0].Inputs, vec!["rest.request"]);

	assert_eq!(Rest[0].Outputs, vec!["rest.schema"]);

	assert_eq!(Rest[0].Requires, vec!["filesystem"]);

	assert_eq!(Rest[0].Provides, vec!["rest-schema"]);

	let Cocoon = Declare::Exports(
		&Root.join("Element").join("Cocoon").join("Source").join("Export.ts"),
	)
	.expect("Cocoon payloads");

	assert_eq!(Cocoon.len(), 3);

	assert_eq!(Cocoon[0].Operation, "protocol");

	assert_eq!(Cocoon[0].Provides, vec!["cocoon-protocol"]);
}

#[test]
fn Invalid_Payload_Declaration_Is_Refused() {
	let Base = std::env::temp_dir()
		.join(format!("land-exchange-invalid-{}", std::process::id()));

	let _ = std::fs::remove_dir_all(&Base);

	let Rust = Base
		.join("Element")
		.join("Fake")
		.join("Configuration")
		.join("Source")
		.join("Export.rs");

	std::fs::create_dir_all(Rust.parent().expect("Rust parent"))
		.expect("create Rust scratch");

	std::fs::write(
		&Rust,

		"pub const DIALECT:&str = \"fake.dialect@0.1|alpha\";\npub const EXPORTS:&str = \"alpha|a|b\";\n",
	)
	.expect("write Rust scratch");

	let Error =
		Declare::Exports(&Rust).expect_err("malformed Rust payload is refused");

	assert!(Error.contains("five fields"), "unexpected error: {Error}");

	let Ts =
		Base.join("Element").join("FakeTs").join("Source").join("Export.ts");

	std::fs::create_dir_all(Ts.parent().expect("TS parent"))
		.expect("create TS scratch");

	std::fs::write(
		&Ts,

		"export const DIALECT = \"fake.ts@0.1|alpha\";\nexport const EXPORTS = \"alpha|a|b|c|d|e\";\n",
	)
	.expect("write TS scratch");

	assert!(Declare::Exports(&Ts).is_err(), "malformed TS payload is refused");

	let Unknown_Root = Base.join("UnknownRoot");

	let Unknown = Unknown_Root
		.join("Element")
		.join("Unknown")
		.join("Configuration")
		.join("Source")
		.join("Export.rs");

	std::fs::create_dir_all(Unknown.parent().expect("Unknown parent"))
		.expect("create Unknown scratch");

	std::fs::write(
		&Unknown,

		"pub const DIALECT:&str = \"fake.unknown@0.1|alpha\";\npub const EXPORTS:&str = \"beta|a|b|clock|fake-beta\";\n",
	)
	.expect("write Unknown scratch");

	let Error = Dialects::Custom(&Unknown_Root)
		.expect_err("unknown payload operation is refused");

	assert!(Error.contains("outside dialect"), "unexpected error: {Error}");

	let _ = std::fs::remove_dir_all(&Base);
}

#[test]
fn Missing_Payload_Projects_Empty_Lists() {
	let Root = std::env::temp_dir()
		.join(format!("land-exchange-missing-{}", std::process::id()));

	let _ = std::fs::remove_dir_all(&Root);

	let Path = Root
		.join("Element")
		.join("Fake")
		.join("Configuration")
		.join("Source")
		.join("Export.rs");

	std::fs::create_dir_all(Path.parent().expect("scratch parent"))
		.expect("create scratch");

	std::fs::write(
		&Path,
		"pub const DIALECT:&str = \"fake.dialect@0.1|alpha\";\n",
	)
	.expect("write scratch");

	let Exports = Project::Fn(&[], &Root).expect("project");

	assert_eq!(Exports.len(), 1);

	assert_eq!(Exports[0].ID, "Fake/alpha");

	assert!(Exports[0].Inputs.is_empty());

	assert!(Exports[0].Outputs.is_empty());

	assert!(Exports[0].Requires.is_empty());

	assert!(Exports[0].Provides.is_empty());

	let _ = std::fs::remove_dir_all(&Root);
}

#[test]
fn Every_Element_Has_A_Dialect() {
	let Root = Root();

	let Declarations = Scan::Fn(&Root).expect("scan");

	let Catalog = Dialects::All(&Declarations, &Root).expect("dialect catalog");

	let mut Elements = 0;

	for Entry in std::fs::read_dir(Root.join("Element")).expect("Element dir") {
		let Entry = Entry.expect("entry");

		let Name = Entry.file_name().to_string_lossy().to_string();

		if !Entry.path().is_dir() || Name.starts_with('.') {
			continue;
		}

		Elements += 1;

		let Prefix = format!("{}.", Name.to_lowercase());

		assert!(
			Catalog.iter().any(|Each| Each.Name.starts_with(&Prefix)),
			"Element `{}` declares a dialect",
			Name
		);
	}

	assert_eq!(Elements, 17);
}

#[test]
fn Resolve_Reports_The_Host_Requires() {
	let Declarations = Scan::Fn(&Root()).expect("scan");

	let Exports = Project::Fn(&Declarations, &Root()).expect("project");

	let Resolution = Resolve::Fn(&Exports);

	assert_eq!(
		Resolution.Unresolved_Keys(),
		vec!["clock", "filesystem", "socket"]
	);

	assert_eq!(Resolution.Unresolved.len(), 35);

	assert!(Resolution.Resolved.is_empty());
}

#[test]
fn Publish_Writes_And_Reads_Exports() {
	let At = std::env::temp_dir()
		.join(format!("land-exchange-{}.redb", std::process::id()));

	let _ = std::fs::remove_file(&At);

	let Declarations = Scan::Fn(&Root()).expect("scan");

	let Exports = Project::Fn(&Declarations, &Root()).expect("project");

	let Dialects =
		Dialects::All(&Declarations, &Root()).expect("dialect catalog");

	let Dialect_Written =
		Publish::Dialects(&At, &Dialects).expect("publish dialects");

	assert_eq!(Dialect_Written, Dialects.len());

	let Dialect_Rows = Store::Dialect::Read(&At).expect("read dialects");

	assert_eq!(Dialect_Rows.len(), Dialects.len());

	let Written = Publish::Fn(&At, &Exports).expect("publish");

	assert_eq!(Written, Exports.len());

	let Rows = Store::Export::Read(&At).expect("read");

	assert_eq!(Rows.len(), Exports.len());

	let _ = std::fs::remove_file(&At);
}

#[test]
fn Generation_Summary_Matches_The_Generated_File() {
	let Summary = Generation::Fn(&Root()).expect("generation catalog");

	let Expected = Generation::Json(&Summary);

	let At = Root()
		.join("Element")
		.join("Exchange")
		.join("Configuration")
		.join("Generated")
		.join("Generation.json");

	let Actual = std::fs::read_to_string(&At)
		.expect("generated Generation.json is readable");

	assert_eq!(
		Actual,
		Expected,
		"{} is stale; run `Exchange Generation --Root <Land>`",
		At.display()
	);

	let Parsed =
		Hosted::JSON::Parse::Fn(&Actual).expect("generation JSON parses");

	assert_eq!(Parsed["schema"].as_str(), Some("Exchange/Generation"));

	assert_eq!(Parsed["counts"]["owners"].as_u64(), Some(4));

	assert_eq!(Parsed["counts"]["generators"].as_u64(), Some(31));

	assert_eq!(Parsed["counts"]["outputs"].as_u64(), Some(88));
}

#[test]
fn Generation_Summary_Validates_The_Registry_Against_The_Scan() {
	let Summary = Generation::Fn(&Root()).expect("generation catalog");

	let Counts = &Summary.Counts;

	assert_eq!(Counts.Owners, 4);

	assert_eq!(Counts.Generators, 31);

	assert_eq!(Counts.Outputs, 88);

	assert_eq!(Counts.Registered, 4);

	assert_eq!(Counts.Migrated, 1);

	assert_eq!(Counts.Legacy, 26);

	assert_eq!(Counts.Retired, 0);

	assert_eq!(Counts.Dialects, 5);

	assert_eq!(Summary.Owners.len(), 4);

	assert_eq!(Summary.Generators.len(), 31);

	let mut IDs:BTreeSet<String> = BTreeSet::new();

	let mut Outputs:BTreeSet<String> = BTreeSet::new();

	for Row in &Summary.Generators {
		assert!(IDs.insert(Row.ID.clone()), "duplicate id `{}`", Row.ID);

		for Output in &Row.Outputs {
			assert!(
				Outputs.insert(Output.clone()),
				"duplicate output `{Output}`"
			);
		}
	}

	assert_eq!(IDs.len(), 31);

	assert_eq!(Outputs.len(), 88);

	let Common = Summary
		.Owners
		.iter()
		.find(|Each| Each.Name == "Common")
		.expect("Common owner");

	assert_eq!(Common.Root, "Element/Common");

	assert_eq!(Common.Provides, vec!["DTO"]);

	assert_eq!(Common.Dialects, vec!["common.assembly", "common.contract"]);

	assert_eq!(Common.Generators, 0);

	let Exchange = Summary
		.Owners
		.iter()
		.find(|Each| Each.Name == "Exchange")
		.expect("Exchange owner");

	assert_eq!(Exchange.Dialects, vec!["exchange.assembly"]);

	assert_eq!(Exchange.Generators, 2);

	let Maintain = Summary
		.Owners
		.iter()
		.find(|Each| Each.Name == "Maintain")
		.expect("Maintain owner");

	assert_eq!(Maintain.Dialects, vec!["maintain.assembly"]);

	assert_eq!(Maintain.Generators, 24);

	let Water = Summary
		.Owners
		.iter()
		.find(|Each| Each.Name == "Water")
		.expect("Water owner");

	assert_eq!(Water.Dialects, vec!["water.parity"]);

	assert_eq!(Water.Generators, 5);

	let Catalog = Summary
		.Generators
		.iter()
		.find(|Each| Each.ID == "Exchange.Catalog")
		.expect("Exchange.Catalog row");

	assert_eq!(Catalog.Owner, "Exchange");

	assert_eq!(Catalog.Producer, "Exchange::Catalog::Write");

	assert_eq!(
		Catalog.Source,
		"Element/Exchange/Configuration/Source/Catalog.rs"
	);

	assert_eq!(Catalog.Status, "Registered");

	assert_eq!(
		Catalog.Outputs,
		vec!["Element/Exchange/Configuration/Generated/Catalog.json"]
	);

	let Generation_Row = Summary
		.Generators
		.iter()
		.find(|Each| Each.ID == "Exchange.Generation")
		.expect("Exchange.Generation row");

	assert_eq!(Generation_Row.Owner, "Exchange");

	assert_eq!(Generation_Row.Producer, "Exchange::Generation::Write");

	assert_eq!(
		Generation_Row.Source,
		"Element/Exchange/Configuration/Source/Generation.rs"
	);

	assert_eq!(Generation_Row.Status, "Registered");

	assert_eq!(
		Generation_Row.Outputs,
		vec!["Element/Exchange/Configuration/Generated/Generation.json"]
	);

	let DTO = Summary
		.Generators
		.iter()
		.find(|Each| Each.ID == "Maintain.Codegen.DTO")
		.expect("Maintain.Codegen.DTO row");

	assert_eq!(DTO.Owner, "Maintain");

	assert_eq!(DTO.Producer, "Maintain Codegen DTO");

	assert_eq!(
		DTO.Source,
		"Element/Maintain/Configuration/Source/Codegen/DTO.rs"
	);

	assert_eq!(DTO.Status, "Migrated");

	assert_eq!(
		DTO.Outputs,
		vec![
			"Element/Sky/Source/Generated/DTO",
			"Element/Mountain/Configuration/Generated/DTO",
		]
	);

	assert!(
		Summary.Generators.iter().all(|Each| Each.ID != "Common.DTO"),
		"the planned Common.DTO row is replaced by Maintain.Codegen.DTO"
	);

	let Reverse = Summary
		.Generators
		.iter()
		.find(|Each| Each.ID == "Maintain.Codegen.Reverse")
		.expect("Maintain.Codegen.Reverse row");

	assert_eq!(
		Reverse.Outputs,
		vec![
			"Element/Cocoon/Source/Protocol/Generated/ReverseRoutes.ts",
			"Element/Cocoon/Source/Protocol/Generated/ReversePolicy.ts#RouteFacts",
		]
	);
}

#[test]
fn Generation_Refuses_Invalid_Registry_Rows() {
	let Assembly = "Element/Maintain/Configuration/Source/Assembly.rs";

	let Owner = "{\"Name\":\"Maintain\",\"Root\":\"Element/Maintain\",\"Provides\":[\"Codegen\"]}";

	let Root = Generation_Scratch(
		"duplicate-id",
		&format!(
			"{{\"Schema\":\"Land.Generation/1\",\"Owners\":[{Owner}],\"Generators\":[{{\"ID\":\"Maintain.Dup\",\"Owner\":\"Maintain\",\"Producer\":\"Maintain\",\"Source\":\"{Assembly}\",\"Status\":\"Legacy\",\"Outputs\":[]}},{{\"ID\":\"Maintain.Dup\",\"Owner\":\"Maintain\",\"Producer\":\"Maintain\",\"Source\":\"{Assembly}\",\"Status\":\"Legacy\",\"Outputs\":[]}}]}}"
		),
	);

	let Error = Generation::Fn(&Root).expect_err("duplicate id is refused");

	assert!(Error.contains("declared twice"), "unexpected error: {Error}");

	let _ = std::fs::remove_dir_all(&Root);

	let Root = Generation_Scratch(
		"duplicate-output",
		&format!(
			"{{\"Schema\":\"Land.Generation/1\",\"Owners\":[{Owner}],\"Generators\":[{{\"ID\":\"Maintain.One\",\"Owner\":\"Maintain\",\"Producer\":\"Maintain\",\"Source\":\"{Assembly}\",\"Status\":\"Legacy\",\"Outputs\":[\"Element/Maintain/Out.rs\"]}},{{\"ID\":\"Maintain.Two\",\"Owner\":\"Maintain\",\"Producer\":\"Maintain\",\"Source\":\"{Assembly}\",\"Status\":\"Legacy\",\"Outputs\":[\"Element/Maintain/Out.rs\"]}}]}}"
		),
	);

	let Error = Generation::Fn(&Root).expect_err("duplicate output is refused");

	assert!(Error.contains("two producers"), "unexpected error: {Error}");

	let _ = std::fs::remove_dir_all(&Root);

	let Root = Generation_Scratch(
		"unknown-owner",
		&format!(
			"{{\"Schema\":\"Land.Generation/1\",\"Owners\":[{Owner}],\"Generators\":[{{\"ID\":\"Maintain.Row\",\"Owner\":\"Unknown\",\"Producer\":\"Maintain\",\"Source\":\"{Assembly}\",\"Status\":\"Legacy\",\"Outputs\":[]}}]}}"
		),
	);

	let Error = Generation::Fn(&Root).expect_err("unknown owner is refused");

	assert!(Error.contains("unknown owner"), "unexpected error: {Error}");

	let _ = std::fs::remove_dir_all(&Root);

	let Root = Generation_Scratch(
		"bad-output",
		&format!(
			"{{\"Schema\":\"Land.Generation/1\",\"Owners\":[{Owner}],\"Generators\":[{{\"ID\":\"Maintain.Row\",\"Owner\":\"Maintain\",\"Producer\":\"Maintain\",\"Source\":\"{Assembly}\",\"Status\":\"Legacy\",\"Outputs\":[\"Elsewhere/Out.rs\"]}}]}}"
		),
	);

	let Error = Generation::Fn(&Root).expect_err("foreign output is refused");

	assert!(Error.contains("is not under"), "unexpected error: {Error}");

	let _ = std::fs::remove_dir_all(&Root);

	let Root = Generation_Scratch(
		"bad-status",
		&format!(
			"{{\"Schema\":\"Land.Generation/1\",\"Owners\":[{Owner}],\"Generators\":[{{\"ID\":\"Maintain.Row\",\"Owner\":\"Maintain\",\"Producer\":\"Maintain\",\"Source\":\"{Assembly}\",\"Status\":\"Bogus\",\"Outputs\":[]}}]}}"
		),
	);

	let Error = Generation::Fn(&Root).expect_err("unknown status is refused");

	assert!(Error.contains("unknown Status"), "unexpected error: {Error}");

	let _ = std::fs::remove_dir_all(&Root);
}

/// Write a scratch tree with one Maintain assembly and one generation registry.
fn Generation_Scratch(Tag:&str, Registry:&str) -> PathBuf {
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

	let Model = Root.join("Element").join("Maintain").join("Model");

	std::fs::create_dir_all(&Model).expect("create model scratch");

	std::fs::write(Model.join("Generation.json"), Registry)
		.expect("write registry scratch");

	Root
}
