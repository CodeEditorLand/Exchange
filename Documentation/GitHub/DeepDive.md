# [**Exchange**][Exchange] 🔁 Deep Dive

[`Exchange`][Exchange] 🔁 is the Element-agnostic export plane of
[`Land`][Land] 🏞️. It reads each Element's Composite assembly as source,
projects `Composite::Vocabulary::Export::Export::Struct` records under
`<element>.assembly` dialects, resolves `Requires` against `Provides`, and
publishes the `Store::Interface::Export` family. It also derives the
cross-Element generation catalog from the [Maintain][Maintain] 💪🏻 registry and
provides the atlas, generated checks and proposal reverse-projection.

---

## Table of Contents 📑

1. [Core Architecture Principles](#core-architecture-principles)
2. [Source Tree](#source-tree)
3. [Module Reference](#module-reference)
4. [Data Shapes](#data-shapes)
5. [Limits and Gates](#limits-and-gates)
6. [Related Documentation](#related-documentation)

---

## Core Architecture Principles 🏛️

| Principle                             | Description                                                                                                      | Key Components                                                          |
| ------------------------------------- | ---------------------------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------- |
| **Source-only scan**                  | Reads each Element's `Assembly.rs` as source with `syn`; never imports or compiles another Element's crate       | `Configuration/Source/Scan.rs`, `Configuration/Source/Declare.rs`       |
| **One envelope, many dialects**       | Projects every declaration under `<element>.assembly` or a custom dialect                                        | `Configuration/Source/Project.rs`, `Configuration/Source/Dialects.rs`   |
| **Requirements resolved**             | Matches `Requires` against `Provides` and reports every miss as a `(Requirer, Key)` pair                         | `Configuration/Source/Resolve.rs`                                       |
| **Derived, not hand-kept**            | Catalog and generation rows and counts are rebuilt from source and the registry on every call                    | `Configuration/Source/Catalog.rs`, `Configuration/Source/Generation.rs` |
| **Store-family publication**          | Writes `Export`, `Dialect`, `Proposal` and `Reading` families; the Store crate validates each row                | `Configuration/Source/Publish.rs`                                       |
| **No [Maintain][Maintain] 💪🏻 import** | Reads the generation registry as JSON data and keeps no second generator list                                    | `Configuration/Source/Generation.rs`                                    |
| **Deterministic artifacts**           | Shared JSON layout: sorted rows, inline scalar arrays, inline flat rows, two-space indentation, trailing newline | `Configuration/Source/Catalog/Layout/Render.rs`                         |

---

## Source Tree 🌳

The Element has these top-level entries relative to its root:

```text
.
+-- Cargo.toml
+-- README.md
+-- Configuration/
|   +-- Build.rs
|   +-- Generated/
|   |   +-- Catalog.json
|   |   +-- Generation.json
|   +-- Source/                     (see Architecture.md for the module tree)
+-- Proposal/
|   +-- Example.proposal
|   +-- Family.proposal
|   +-- StateMachine.proposal
|   +-- Wiring.proposal
+-- Source/
|   +-- Template.rs
+-- Test/                            (61 files across seven targets)
    +-- Assembly.rs
    +-- Atlas.rs, Atlas/{AtlasIngestsTheTreeAndItself,AtlasIsOrderIndependentAndRoundTrips,Support}.rs
    +-- CLI.rs, CLI/{ALowercaseSpellingIsRefused,BareInvocationHasNoVerb,EveryVerbParses,PublishTakesRootAndStore}.rs
    +-- Exchange.rs, Exchange/{Declare,Dialects,Project,Publish,Resolve,Scan,Summary,Support}.rs
    +-- GeneratedChecks.rs, GeneratedChecks/{GeneratedCompatibilityChecksCoverEveryDialect,GeneratedConformanceChecksCoverEveryExport,Support}.rs
    +-- Proposals.rs, Proposals/{EveryProposalFileProducesAReading,ExampleProposalReusesTheRestSchemaDialect,ProposalsAndReadingsPublishAndReadBack,Support}.rs
    +-- Recurse.rs, Recurse/{ConflictingDialectIsReported,ExistingAtlasNodeIsReusedAndClassified,NewExportWithUnresolvedRequirementIsReported,NewWiringNodeIsClassifiedAsComponent,ReusingExistingArtifactsReportsReuse,StoreFamilyNodeIsReusedAndClassified,Support}.rs
```

---

## Module Reference 🔬

### Atlas 🗺️

`Configuration/Source/Atlas.rs` builds the nested
`Composite::Structure::Atlas::Atlas::Struct` graph.

| Path                                               | Role                                                                       |
| -------------------------------------------------- | -------------------------------------------------------------------------- |
| `Configuration/Source/Atlas/Groups.rs`             | Source groups walked from the root.                                        |
| `Configuration/Source/Atlas/Skip.rs`               | Directories never walked.                                                  |
| `Configuration/Source/Atlas/Walk.rs`               | Walks one directory tree into `Directory`, `File` and `Declaration` nodes. |
| `Configuration/Source/Atlas/Atlas_Nodes.rs`        | Scans Element `AtlasNodes.rs`/`.ts` files for semantic nodes.              |
| `Configuration/Source/Atlas/Atlas_Nodes_Walk.rs`   | Walks an Element tree for Atlas node files.                                |
| `Configuration/Source/Atlas/Node_ID.rs`            | Maps a source path to a `Land/<relative>` node id.                         |
| `Configuration/Source/Atlas/Semantic.rs`           | Adds the [Exchange][Exchange] 🔁 catalog and Store family catalog nodes.   |
| `Configuration/Source/Atlas/Store_Family_Nodes.rs` | Builds Store family nodes from `Store::Foundation::Family::All::Fn()`.     |

Groups are `Element`, `Substrate`, `Container`, `Documentation`, `Model`,
`Require`, `Script` and `Generated`. Skipped directories are `Target`, `target`,
`node_modules`, `Dependency`, `.git`, `.turbo`, `.cargo`, `dist`, `build`,
`out`, `obj` and `vendor`; hidden directories are skipped as well. The atlas
adds `Land/Self` with `ingestor` and `model` attributes.

- **Limits.** Structural plus declaration-level, not semantic: a Rust or
  TypeScript parse failure keeps the file node and skips its declarations. The
  semantic catalog covers [Exchange][Exchange] 🔁 dialects and exports, Store
  families and Element Atlas node files ([Rest][Rest] ⛱️'s Watch machine and
  [Mountain][Mountain] ⛰️'s Wiring graph). The atlas is in memory and rebuilt on
  every call.

### Catalog 📦

`Configuration/Source/Catalog.rs` builds the catalog summary and its generated
JSON.

| Path                                                    | Role                                                                                          |
| ------------------------------------------------------- | --------------------------------------------------------------------------------------------- |
| `Configuration/Source/Catalog/JSON.rs`                  | Renders the deterministic catalog JSON.                                                       |
| `Configuration/Source/Catalog/Json/Document.rs`         | Document field order (`schema`, `version`, `counts`, `unresolvedKeys`, `elements`, `custom`). |
| `Configuration/Source/Catalog/Model/Summary.rs`         | Whole summary: counts, unresolved keys, Element rows, custom rows.                            |
| `Configuration/Source/Catalog/Model/Counts.rs`          | Pinned counts.                                                                                |
| `Configuration/Source/Catalog/Model/Element_Row.rs`     | One Element assembly summary.                                                                 |
| `Configuration/Source/Catalog/Model/Capability_Row.rs`  | One capability row (`key`, `requires`).                                                       |
| `Configuration/Source/Catalog/Model/Custom_Row.rs`      | One custom dialect summary.                                                                   |
| `Configuration/Source/Catalog/Layout/Render.rs`         | Shared deterministic JSON renderer.                                                           |
| `Configuration/Source/Catalog/Layout/Formatter.rs`      | Pretty formatter that switches to inline separators inside `Inline` values.                   |
| `Configuration/Source/Catalog/Layout/Inline_Strings.rs` | Inline scalar string arrays.                                                                  |
| `Configuration/Source/Catalog/Layout/Inline_Rows.rs`    | Inline flat row objects.                                                                      |
| `Configuration/Source/Catalog/Write.rs`                 | Writes `Configuration/Generated/Catalog.json`.                                                |
| `Configuration/Source/Catalog/Generated.rs`             | Resolves the catalog path under a Land root.                                                  |
| `Configuration/Source/Catalog/Relative.rs`              | Turns a declaration path into a forward-slash relative path.                                  |

`Catalog::Fn` runs `Scan::Fn`, `Project::Fn`, `Dialects::All::Fn`,
`Dialects::Custom::Fn` and `Resolve::Fn`, then counts `capability` and
`material` exports, counts custom dialect operation exports, classifies each
unresolved edge as assembly or custom by the requiring export's dialect, and
builds one `Element_Row` per declaration and one `Custom_Row` per custom
dialect.

- **Limits.** Counts are pinned by tests; adding an assembly, material,
  capability, dialect operation or requirement edge changes the summary. The
  summary is rebuilt on every call; `Write::Fn` refreshes the checked-in file
  when the rendered bytes differ. `Layout::Render::Fn` is shared with
  `Generation::Json::Fn`.

### Checks ✅

`Configuration/Source/Checks.rs` generates checks from the current codebase in
memory.

| Path                                                                 | Role                                                               |
| -------------------------------------------------------------------- | ------------------------------------------------------------------ |
| `Configuration/Source/Checks/Compatibility/Dialect_Compatibility.rs` | Four checks per dialect: self, minor bump, patch bump, major bump. |
| `Configuration/Source/Checks/Compatibility/Expected.rs`              | Independent compatibility oracle.                                  |
| `Configuration/Source/Checks/Compatibility/Compatibility_Check.rs`   | Check shape: `Dialect`, `Consumer`, `Provider`, `Expected`.        |
| `Configuration/Source/Checks/Conformance/Export_Conformance.rs`      | One check per export.                                              |
| `Configuration/Source/Checks/Conformance/Coverage.rs`                | Verifies four checks per dialect and one per export.               |
| `Configuration/Source/Checks/Conformance/Conformance_Check.rs`       | Check shape: `ID`, `Dialect`, `Operation`.                         |
| `Configuration/Source/Checks/Atlas/Atlas_Checks.rs`                  | One check per atlas node.                                          |
| `Configuration/Source/Checks/Atlas/Atlas_Coverage.rs`                | Verifies node coverage, parent resolution and depth bounds.        |
| `Configuration/Source/Checks/Atlas/Atlas_Check.rs`                   | Check shape: `ID`, `Parent`, `Depth`.                              |

- **Limits.** Checks are generated in memory; no test file is written and no
  store is opened. The expected compatibility values encode the version policy;
  changing the policy requires updating the oracle. Coverage reports the first
  missing item.

### CLI 💻

`Configuration/Source/CLI.rs` declares the parser tree and the dispatch.

| Path                                                  | Role                                                                           |
| ----------------------------------------------------- | ------------------------------------------------------------------------------ |
| `Configuration/Source/CLI/Root.rs`                    | Clap root parser named [`Exchange`][Exchange] 🔁 with one optional subcommand. |
| `Configuration/Source/CLI/Verb.rs`                    | Closed verb enum, one variant per PascalCase command spelling.                 |
| `Configuration/Source/CLI/Run.rs`                     | Dispatches each verb; `None` dispatches `Summary`.                             |
| `Configuration/Source/CLI/Version.rs`                 | Compile-time build identity.                                                   |
| `Configuration/Source/CLI/Run/Current.rs`             | Process current directory.                                                     |
| `Configuration/Source/CLI/Run/Summary.rs`             | Prints combined counts and unresolved keys.                                    |
| `Configuration/Source/CLI/Run/Inspect.rs`             | Read-only verb handlers.                                                       |
| `Configuration/Source/CLI/Run/Inspect/Scan.rs`        | Prints each Element assembly.                                                  |
| `Configuration/Source/CLI/Run/Inspect/Project.rs`     | Prints export counts.                                                          |
| `Configuration/Source/CLI/Run/Inspect/Dialects.rs`    | Prints every dialect and its operations.                                       |
| `Configuration/Source/CLI/Run/Inspect/Resolve.rs`     | Prints every link and miss.                                                    |
| `Configuration/Source/CLI/Run/Inspect/Atlas.rs`       | Prints node count, maximum depth and digest.                                   |
| `Configuration/Source/CLI/Run/Artifact.rs`            | Artifact and publish verb handlers.                                            |
| `Configuration/Source/CLI/Run/Artifact/Catalog.rs`    | Writes the catalog summary.                                                    |
| `Configuration/Source/CLI/Run/Artifact/Generation.rs` | Writes the generation catalog.                                                 |
| `Configuration/Source/CLI/Run/Artifact/Publish.rs`    | Publishes into the Knowledge store.                                            |
| `Configuration/Source/CLI/Run/Artifact/Recurse.rs`    | Reverse-projects one proposal or all proposals.                                |

- **Limits.** The CLI prints human-readable lines; only `Catalog` and
  `Generation` write JSON artifacts. `Root` owns the parser and `Verb` owns the
  verb set; `Run` owns dispatch only and does not own verb behaviour.

### Declare 📝

`Configuration/Source/Declare.rs` parses one Element's `Element_Assembly!`
source, its `DIALECT`/`EXPORTS` constants and its `NODES` constant.

| Path                                                   | Role                                                                               |
| ------------------------------------------------------ | ---------------------------------------------------------------------------------- |
| `Configuration/Source/Declare/Contract/Declaration.rs` | `Element`, `Materials`, `Requires`, `Provides`, `Source`.                          |
| `Configuration/Source/Declare/Contract/Material.rs`    | `Name`, `Division`, `Operation`, `Input`, `Output`; camelCase serialization.       |
| `Configuration/Source/Declare/Contract/Payload.rs`     | `Operation`, `Inputs`, `Outputs`, `Requires`, `Provides`; camelCase serialization. |
| `Configuration/Source/Declare/Dialect/Rust.rs`         | Rust `DIALECT` reader.                                                             |
| `Configuration/Source/Declare/Dialect/TypeScript.rs`   | TypeScript `DIALECT` reader.                                                       |
| `Configuration/Source/Declare/Exports/Rust.rs`         | Rust `EXPORTS` reader.                                                             |
| `Configuration/Source/Declare/Exports/TypeScript.rs`   | TypeScript `EXPORTS` reader.                                                       |
| `Configuration/Source/Declare/Payloads.rs`             | Compact `EXPORTS` grammar.                                                         |
| `Configuration/Source/Declare/Payloads/List.rs`        | Comma-separated list parser.                                                       |
| `Configuration/Source/Declare/Raw/ImplParse.rs`        | `Element_Assembly!` body parser.                                                   |
| `Configuration/Source/Declare/Raw/Material_Parse.rs`   | Five-field material tuple parser.                                                  |
| `Configuration/Source/Declare/Raw/Strings.rs`          | Bracketed string-list parser.                                                      |
| `Configuration/Source/Declare/Nodes.rs`                | `NODES` constant reader for `AtlasNodes.rs`/`.ts`.                                 |
| `Configuration/Source/Declare/TypeScript_Reexport.rs`  | `default as DIALECT`/`EXPORTS` re-export resolver.                                 |
| `Configuration/Source/Declare/TypeScript_String.rs`    | Double-quoted TypeScript string reader.                                            |

- **Limits.** Reads only the first `Element_Assembly!`, `DIALECT`, `EXPORTS` and
  `NODES` constant in one file. Does not resolve Division identifiers through
  `Composite::Vocabulary::Catalogue`. Reads source only; never compiles or
  imports the Element crate. `Contract::Material::Struct` and
  `Contract::Payload::Struct` are reused by the catalog rows.

### Dialects 🧩

`Configuration/Source/Dialects.rs` builds the assembly and custom dialect
catalog.

| Path                                             | Role                                                          |
| ------------------------------------------------ | ------------------------------------------------------------- |
| `Configuration/Source/Dialects/All.rs`           | Merged assembly plus custom catalog; duplicate names refused. |
| `Configuration/Source/Dialects/Check.rs`         | Every export names a known dialect and a declared operation.  |
| `Configuration/Source/Dialects/Custom.rs`        | Reads custom `Export.rs`/`Export.ts` declarations.            |
| `Configuration/Source/Dialects/CustomDialect.rs` | `Owner`, `Dialect`, `Payloads`, `Source`.                     |
| `Configuration/Source/Dialects/Name.rs`          | `<element-lowercase>.assembly`.                               |
| `Configuration/Source/Dialects/Operations.rs`    | `["capability", "material"]`.                                 |
| `Configuration/Source/Dialects/Version.rs`       | `0.1`.                                                        |

Custom dialects are read from `<Element>/Configuration/Source/Export.rs`,
`<Element>/Configuration/Source/Runtime/Export.rs`, `<Element>/Source/Export.ts`
and `<Element>/Source/Runtime/Export.ts`. A payload operation outside the
declared dialect is refused.

- **Limits.** Assembly dialects are derived; custom dialects are declared by one
  `DIALECT` constant per `Export.rs`/`Export.ts` plus an optional `EXPORTS`
  payload constant. The catalog is rebuilt from source on each scan.

### Generation 🧬

`Configuration/Source/Generation.rs` derives the cross-Element generation
catalog from the [Maintain][Maintain] 💪🏻 registry and validates it against the
[Exchange][Exchange] 🔁 scan.

| Path                                                          | Role                                                                               |
| ------------------------------------------------------------- | ---------------------------------------------------------------------------------- |
| `Configuration/Source/Generation/Artifact/Registry.rs`        | Registry path `Element/Maintain/Model/Generation.json`.                            |
| `Configuration/Source/Generation/Artifact/Generated.rs`       | Output path `Configuration/Generated/Generation.json`.                             |
| `Configuration/Source/Generation/Artifact/Write.rs`           | Writes the generation JSON.                                                        |
| `Configuration/Source/Generation/JSON.rs`                     | Renders the deterministic generation JSON.                                         |
| `Configuration/Source/Generation/Json/Document.rs`            | Document field order (`schema`, `version`, `counts`, `owners`, `generators`).      |
| `Configuration/Source/Generation/Ledger.rs`                   | `Land.Generation/1` registry document shape.                                       |
| `Configuration/Source/Generation/Ledger/Owner.rs`             | Registry owner row (`Name`, `Root`, `Provides`).                                   |
| `Configuration/Source/Generation/Ledger/Row.rs`               | Registry generator row (`ID`, `Owner`, `Producer`, `Source`, `Status`, `Outputs`). |
| `Configuration/Source/Generation/Model/Summary.rs`            | Counts, owner rows, generator rows.                                                |
| `Configuration/Source/Generation/Model/Counts.rs`             | Owner, generator, output, status and dialect counts.                               |
| `Configuration/Source/Generation/Model/Owner_Row.rs`          | Owner row derived from the registry and scan.                                      |
| `Configuration/Source/Generation/Model/Generator_Row.rs`      | Generator row projected from the registry.                                         |
| `Configuration/Source/Generation/Support/Output_Ok.rs`        | Output-path validation.                                                            |
| `Configuration/Source/Generation/Support/Scanned_Dialects.rs` | Dialects [Exchange][Exchange] 🔁 scans for each Element.                           |

The validator requires registry schema `Land.Generation/1`, non-empty owner
names, `Root` exactly `Element/<Name>`, an existing root, a non-empty
`Provides`, at least one scanned dialect and unique owner names. Each generator
requires non-empty `ID`, `Owner`, `Producer`, `Source` and `Status`, a unique
`ID`, a known owner, a status in `Registered`/`Migrated`/`Legacy`/`Retired`, an
existing `Source` under the owner root, and valid outputs. Outputs are
Land-root-relative paths under `Element/<Element>/` or `Target/` with an
optional `#Section` suffix; a duplicate output is refused unless it is in the
registry `Overlaps` allowlist, and `Retired` rows skip the duplicate-output
check.

- **Limits.** Reads only the standard `Element/Maintain/Model/Generation.json`
  path. Output existence is not required because several outputs are build-time
  artifacts under `Target/`. Findings, the splice allowlist and generator
  discovery stay owned by [Maintain][Maintain] 💪🏻.

### Project 🏗️

`Configuration/Source/Project.rs` projects declarations and custom dialect
operations into `Composite::Vocabulary::Export::Export::Struct` records.

- **Assembly exports.** One `capability` record per `Provides` key
  (`<Element>/<Key>`, schema `Composite/Assembly`, version `0.0.1`, assembly
  `Requires` and the key as `Provides`); one `material` record per material
  (`<Element>/<Name>`, schema `<Division>/<Operation>`, version `0.0.1`,
  `[Input]` and `[Output]`).
- **Custom operations.** One record per operation (`<Owner>/<Operation>`, schema
  `Composite/Dialect`, dialect version, payload lists from `EXPORTS` or empty
  lists).
- **Checks.** Records are sorted by `ID`, duplicate IDs are refused, and
  `Dialects::Check::Fn` validates every record against the dialect catalog.

`Configuration/Source/Project/Version.rs` holds the assembly record version
`0.0.1`.

- **Limits.** Custom payloads are declared in source only; an operation without
  an `EXPORTS` record projects with empty lists. Resolution and persistence
  belong to `Resolve` and `Publish`.

### Publish 📤

`Configuration/Source/Publish.rs` writes records into one Knowledge store.

| Path                                        | Role                          |
| ------------------------------------------- | ----------------------------- |
| `Configuration/Source/Publish/Dialects.rs`  | Writes the `Dialect` family.  |
| `Configuration/Source/Publish/Proposals.rs` | Writes the `Proposal` family. |
| `Configuration/Source/Publish/Readings.rs`  | Writes the `Reading` family.  |

- **Limits.** One write per family; a refused row fails the whole write. Publish
  does not run resolution; callers run `Resolve` when they want the report. It
  does not create or select a store; the caller owns the path.

### Recurse ↩️

`Configuration/Source/Recurse.rs` reverse-projects a proposal into the current
tree.

| Path                                           | Role                                                                                                                |
| ---------------------------------------------- | ------------------------------------------------------------------------------------------------------------------- |
| `Configuration/Source/Recurse/Classify.rs`     | Promotion placement classifier.                                                                                     |
| `Configuration/Source/Recurse/Proposals.rs`    | Reads every `Proposal/*.proposal` file.                                                                             |
| `Configuration/Source/Recurse/Read_All.rs`     | Returns one reading per proposal.                                                                                   |
| `Configuration/Source/Recurse/Reading.rs`      | `Proposal`, `Placement`, `Reuse`, `Overlaps`, `Conflicts`, `Additions`, `Unresolved`, `Impact`, `Checks`, `Digest`. |
| `Configuration/Source/Recurse/Reading/Text.rs` | Canonical reading text: one label and value per line.                                                               |

The classifier reads proposal node kinds, dialects, exports and ids. It returns
`state-machine`, `mlir-component`, `store-family`, `mlir-guard`, `element`,
`substrate` or `keep-local`. Existing nodes are the Element Atlas nodes plus the
Store family semantic nodes.

- **Limits.** The full file/declaration Atlas is not scanned. The reading is in
  memory; no lifecycle state or persistence exists. A proposal never edits the
  codebase.

### Resolve 🔗

`Configuration/Source/Resolve.rs` matches `Requires` against `Provides` across
every export.

| Path                                                         | Role                                                       |
| ------------------------------------------------------------ | ---------------------------------------------------------- |
| `Configuration/Source/Resolve/Link.rs`                       | `Requirer`, `Key`, `Providers`.                            |
| `Configuration/Source/Resolve/Resolution.rs`                 | `Resolved` links and `Unresolved` `(Requirer, Key)` pairs. |
| `Configuration/Source/Resolve/Resolution/Unresolved_Keys.rs` | Distinct unresolved keys, sorted.                          |

- **Limits.** The resolver treats every provided key as a global capability;
  versioned compatibility and host-level providers are outside this layer. An
  export is never resolved against its own `Provides`.

### Entry and Support 🧱

| Path                               | Role                                                                                                                                                       |
| ---------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `Configuration/Source/Library.rs`  | Crate root: module declarations and `Version` (`CARGO_PKG_VERSION`).                                                                                       |
| `Configuration/Source/Main.rs`     | Binary entry: `Hosted::CLI_Main!(CLI)`; a dispatch error prints to standard error and exits non-zero.                                                      |
| `Configuration/Source/Assembly.rs` | [Exchange][Exchange] 🔁's Composite assembly: five materials, requires `filesystem`, provides `exchange`.                                                  |
| `Configuration/Source/Scan.rs`     | Finds and parses every Element `Assembly.rs` (standard or `Runtime/`).                                                                                     |
| `Configuration/Build.rs`           | Emits version and build identity through `Identity::Emit::Standard::Fn`.                                                                                   |
| `Source/Template.rs`               | Index-card template (`Emoji` and `Template`), scanned by [Maintain][Maintain] 💪🏻's `Grammar::Template!` and compiled into [Maintain][Maintain]'s registry. |
| `Cargo.toml`                       | Library and binary targets, dependencies and seven test targets.                                                                                           |
| `Proposal/`                        | Checked-in proposal examples.                                                                                                                              |
| `Test/`                            | 61 test files across seven targets.                                                                                                                        |

`Scan::Fn` reads `Element/<Name>/Configuration/Source/Assembly.rs` then
`<Element>/Configuration/Source/Runtime/Assembly.rs`, sorts declarations by
Element, skips an Element without an assembly, and refuses an unparsable
declaration.

---

## Data Shapes 🧾

**Export record (`Composite::Vocabulary::Export::Export::Struct`):**

| Field       | Meaning                                                                  |
| ----------- | ------------------------------------------------------------------------ |
| `ID`        | `<Element>/<Key>`, `<Element>/<Name>` or `<Owner>/<Operation>`.          |
| `Owner`     | Owning Element or owner namespace.                                       |
| `Dialect`   | `<element-lowercase>.assembly` or the custom dialect name.               |
| `Operation` | `capability`, `material` or the custom operation name.                   |
| `Schema`    | `Composite/Assembly`, `<Division>/<Operation>` or `Composite/Dialect`.   |
| `Version`   | `0.0.1` for assembly records; the dialect version for custom records.    |
| `Inputs`    | `[Input]` for a material or the custom payload inputs.                   |
| `Outputs`   | `[Output]` for a material or the custom payload outputs.                 |
| `Requires`  | Assembly `Requires` for a capability or the custom payload requirements. |
| `Provides`  | `[Key]` for a capability or the custom payload providers.                |
| `Source`    | Declaration file path.                                                   |

**Dialect descriptor (`Composite::Vocabulary::Dialect::Dialect::Struct`):**
`Name`, `Version`, `Operations`. Assembly dialects have version `0.1` and
operations `capability` and `material`.

**`Configuration/Generated/Catalog.json`:**

```json
{
	"schema": "Exchange/Catalog",
	"version": "1",
	"counts": {
		"assemblies": 12,
		"dialects": 19,
		"capabilities": 13,
		"materials": 79,
		"assemblyExports": 92,
		"customDialects": 7,
		"customDialectOperations": 18,
		"exports": 110,
		"unresolved": 35,
		"unresolvedAssembly": 17,
		"unresolvedCustom": 18
	},
	"unresolvedKeys": ["clock", "filesystem", "socket"],
	"elements": [
		{
			"element": "Air",
			"dialect": "air.assembly",
			"source": "Element/Air/Configuration/Source/Assembly.rs",
			"requires": ["clock", "socket"],
			"capabilities": [
				{ "key": "daemon", "requires": ["clock", "socket"] }
			],
			"materials": [
				{
					"name": "Daemon",
					"division": "Motion",
					"operation": "Invoke",
					"input": "command",
					"output": "status"
				}
			]
		}
	],
	"custom": [
		{
			"owner": "Rest",
			"dialect": "rest.schema",
			"version": "0.1",
			"source": "Element/Rest/Configuration/Source/Export.rs",
			"operations": ["schema", "protocol"],
			"exports": [
				{
					"operation": "schema",
					"inputs": ["rest.request"],
					"outputs": ["rest.schema"],
					"requires": ["filesystem"],
					"provides": ["rest-schema"]
				}
			]
		}
	]
}
```

**`Configuration/Generated/Generation.json`:**

```json
{
	"schema": "Exchange/Generation",
	"version": "1",
	"counts": {
		"owners": 4,
		"generators": 31,
		"outputs": 87,
		"registered": 4,
		"migrated": 1,
		"legacy": 26,
		"retired": 0,
		"dialects": 5
	},
	"owners": [
		{
			"name": "Common",
			"root": "Element/Common",
			"provides": ["DTO"],
			"dialects": ["common.assembly", "common.contract"],
			"generators": 0
		}
	],
	"generators": [
		{
			"id": "Exchange.Catalog",
			"owner": "Exchange",
			"producer": "Exchange::Catalog::Write",
			"source": "Element/Exchange/Configuration/Source/Catalog.rs",
			"status": "Registered",
			"outputs": ["Element/Exchange/Configuration/Generated/Catalog.json"]
		}
	]
}
```

**Proposal and reading:** a proposal is
`Composite::Structure::Proposal::Proposal::Struct` with `ID`, `Owner`, `Title`,
`Intent`, `Dialects`, `Exports`, `Nodes`, `Constraints` and a `Digest`. A
`Reading` carries `Proposal`, `Placement`, `Reuse`, `Overlaps`, `Conflicts`,
`Additions`, `Unresolved`, `Impact`, `Checks` and a 64-character SHA-256
`Digest`.

---

## Limits and Gates 🚧

| Limit                       | Detail                                                                                                                                                                                                                                                                                           |
| --------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| Standard paths only         | Reads `Configuration/Source/Assembly.rs` or `<Element>/Configuration/Source/Runtime/Assembly.rs`; `Export.rs` under `<Element>/Configuration/Source/` or `<Element>/Configuration/Source/Runtime/`; `Export.ts` under `<Element>/Source/` or `<Element>/Source/Runtime/`; `AtlasNodes.rs`/`.ts`. |
| First declaration only      | Reads the first `Element_Assembly!`, `DIALECT`, `EXPORTS` and `NODES` in one file.                                                                                                                                                                                                               |
| Optional custom payloads    | An operation without an `EXPORTS` record projects with empty input, output, requirement and provider lists; payloads have no separate schema or version.                                                                                                                                         |
| TypeScript payload parser   | Accepts double-quoted `export const EXPORTS = "..."` or a `default as EXPORTS` re-export whose leaf holds a double-quoted string; no template literals or escapes.                                                                                                                               |
| Elements without assemblies | [Cocoon][Cocoon] 🦋, [Sky][Sky] 🌌, [Water][Water] 💧, [Wind][Wind] 🍃 and [Worker][Worker] 🍩 have no `Assembly.rs`; their custom dialects project as `Composite/Dialect` operations only.                                                                                                      |
| Atlas scope                 | Structural plus declaration-level; semantic layers are the [Exchange][Exchange] 🔁 catalog, Store families and Element Atlas node files ([Rest][Rest] ⛱️'s Watch machine, [Mountain][Mountain] ⛰️'s Wiring graph).                                                                               |
| Resolution scope            | Global capability keys; versioned compatibility and host-level providers are outside this layer.                                                                                                                                                                                                 |
| Recurse scope               | Reads catalogs, exports, Store families and Element Atlas nodes, not the full file/declaration Atlas.                                                                                                                                                                                            |
| Publish scope               | Persists proposals and readings; decisions, lifecycle and owner routing are outside this layer.                                                                                                                                                                                                  |
| Generation scope            | Reads only `Element/Maintain/Model/Generation.json`; checks output paths without requiring build-time `Target/` outputs to exist; [Maintain][Maintain] 💪🏻 owns findings, the splice allowlist and discovery.                                                                                     |
| CLI output                  | Human-readable lines; only `Catalog` and `Generation` write deterministic JSON artifacts.                                                                                                                                                                                                        |

**Test targets:**

| Target                    | File                      | Gates                                                                                                            |
| ------------------------- | ------------------------- | ---------------------------------------------------------------------------------------------------------------- |
| `Assembly`                | `Test/Assembly.rs`        | `Element_Assembly_Test!(Exchange, "Exchange")` folds and validates [Exchange][Exchange] 🔁's assembly.           |
| `CLI`                     | `Test/CLI.rs`             | Every verb parses; a lowercase spelling is refused; a bare invocation has no verb; Publish takes root and store. |
| [`Exchange`][Exchange] 🔁 | `Test/Exchange.rs`        | Declare, Scan, Project, Resolve, Publish, Catalog and Generation.                                                |
| `GeneratedChecks`         | `Test/GeneratedChecks.rs` | Four compatibility checks per dialect; one conformance check per export and coverage.                            |
| `Atlas`                   | `Test/Atlas.rs`           | Atlas tree, self-representation, catalog and semantic nodes, atlas checks.                                       |
| `Recurse`                 | `Test/Recurse.rs`         | Placement, reuse, conflicts and unresolved reporting.                                                            |
| `Proposals`               | `Test/Proposals.rs`       | Every proposal file produces a reading; proposals and readings publish and read back.                            |

**Run the gates:**

```bash
cargo test -p Exchange --offline
```

Tests read the real Element tree through `CARGO_MANIFEST_DIR/../..`; adding or
changing an assembly, a custom dialect or a requirement edge changes the counts.
The pinned counts live in
`Test/Exchange/Summary/Catalog/CatalogSummaryPinsTheCountsAndRows.rs` and
`Test/Exchange/Summary/Generation/GenerationSummaryValidatesTheRegistryAgainstTheScan.rs`.
`Test/Exchange/Summary/Catalog/CatalogSummaryMatchesTheGeneratedFile.rs` and
`Test/Exchange/Summary/Generation/GenerationSummaryMatchesTheGeneratedFile.rs`
compare the checked-in JSON files with the live rendering. After changing a
declaration, regenerate the artifact with `Exchange Catalog --Root <Land>` or
`Exchange Generation --Root <Land>` and update the pins and the README together.

**Pinned counts:**

| Catalog count             | Value | Generation count | Value |
| ------------------------- | ----- | ---------------- | ----- |
| `assemblies`              | 12    | `owners`         | 4     |
| `dialects`                | 19    | `generators`     | 31    |
| `capabilities`            | 13    | `outputs`        | 87    |
| `materials`               | 79    | `registered`     | 4     |
| `assemblyExports`         | 92    | `migrated`       | 1     |
| `customDialects`          | 7     | `legacy`         | 26    |
| `customDialectOperations` | 18    | `retired`        | 0     |
| `exports`                 | 110   | `dialects`       | 5     |
| `unresolved`              | 35    |                  |       |
| `unresolvedAssembly`      | 17    |                  |       |
| `unresolvedCustom`        | 18    |                  |       |

---

## Related Documentation 📖

- [Architecture.md](./Architecture.md) - layer map, scan-to-publish flow and the
  generation catalog.
- [README.md](./README.md) - documentation index and source map.
- [README.md](../../README.md) - [Exchange][Exchange] 🔁 Element overview.
- [README.md](../../../../README.md) - Land overview and Element index.
- [Maintain][Maintain] 💪🏻 - generation registry owner.
- [Rest][Rest] ⛱️ - compiled VS Code tree owner.

---

**Project Maintainers:** Source Open
([Source/Open@Editor.Land](mailto:Source/Open@Editor.Land)) |
[GitHub Repository](https://github.com/CodeEditorLand/Exchange) |
[Report an Issue](https://github.com/CodeEditorLand/Exchange/issues)

---

## Reference Links 🔗

[Air]: https://GitHub.Com/CodeEditorLand/Air
[Cache]: https://GitHub.Com/CodeEditorLand/Cache
[Cocoon]: https://GitHub.Com/CodeEditorLand/Cocoon
[Common]: https://GitHub.Com/CodeEditorLand/Common
[Echo]: https://GitHub.Com/CodeEditorLand/Echo
[Editor]: https://GitHub.Com/DependencyCodeEditorLand/Editor
[Exchange]: https://GitHub.Com/CodeEditorLand/Exchange
[Grove]: https://GitHub.Com/CodeEditorLand/Grove
[Land]: https://GitHub.Com/CodeEditorLand/Land
[Maintain]: https://GitHub.Com/CodeEditorLand/Maintain
[Mist]: https://GitHub.Com/CodeEditorLand/Mist
[Mountain]: https://GitHub.Com/CodeEditorLand/Mountain
[Rest]: https://GitHub.Com/CodeEditorLand/Rest
[SideCar]: https://GitHub.Com/CodeEditorLand/SideCar
[Sky]: https://GitHub.Com/CodeEditorLand/Sky
[Vine]: https://GitHub.Com/CodeEditorLand/Vine
[Water]: https://GitHub.Com/CodeEditorLand/Water
[Wind]: https://GitHub.Com/CodeEditorLand/Wind
[Worker]: https://GitHub.Com/CodeEditorLand/Worker
