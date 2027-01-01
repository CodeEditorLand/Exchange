# [**Exchange**][Exchange] 🔁 Deep Dive

[`Exchange`][Exchange] 🔁 is the Element-agnostic export plane of
[Land][Land] 🏞️. It reads each Element's Composite assembly as source, projects
`Composite::Vocabulary::Export::Export::ExportExport` records under
`<element>.assembly` dialects, resolves `Requires` against `Provides`, and
publishes the `Store::Interface::Export` family. It also derives the
cross-Element generation catalog from the [`Maintain`][Maintain] 💪🏻 registry and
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

| Principle                               | Description                                                                                                                 | Key Components                                                          |
| --------------------------------------- | --------------------------------------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------- |
| **Source-only scan**                    | Reads each Element's `Assembly.rs` as source with `syn`; never imports or compiles another Element's crate                  | `Configuration/Source/Scan.rs`, `Configuration/Source/Declare.rs`       |
| **One envelope, many dialects**         | Projects every declaration under `<element>.assembly` or a custom dialect                                                   | `Configuration/Source/Project.rs`, `Configuration/Source/Dialects.rs`   |
| **Requirements resolved**               | Matches `Requires` against `Provides` and reports every miss as a `(Requirer, Key)` pair                                    | `Configuration/Source/Resolve.rs`                                       |
| **Derived, not hand-kept**              | Catalog and generation rows and counts are rebuilt from source and the registry on every call                               | `Configuration/Source/Catalog.rs`, `Configuration/Source/Generation.rs` |
| **Store-family publication**            | Writes `Export`, `Dialect`, `Proposal` and `Reading` families; the Store crate validates each row                           | `Configuration/Source/Publish.rs`                                       |
| **No [`Maintain`][Maintain] 💪🏻 import** | Reads the published `Target/Knowledge.redb#DerivedGenerationRegistry` rows as typed data and keeps no second generator list | `Configuration/Source/Generation.rs`                                    |
| **Typed summaries, no artifacts**       | Catalog and generation rows are typed Rust values returned in memory; no JSON artifact is written or read back              | `Configuration/Source/Catalog.rs`, `Configuration/Source/Generation.rs` |

---

## Source Tree 🌳

The Element has these top-level entries relative to its root:

```text
.
+-- Cargo.toml
+-- README.md
+-- Configuration/
|   +-- Build.rs
|   +-- Source/                     (see Architecture.md for the module tree)
+-- Proposal/
|   +-- Example.proposal
|   +-- Family.proposal
|   +-- StateMachine.proposal
|   +-- Wiring.proposal
+-- Source/
|   +-- Template.rs
+-- Test/                            (64 files across seven targets)
    +-- Assembly.rs
    +-- Atlas.rs, Atlas/{AssemblyNodesResolveRequiresAgainstOtherElements,AtlasIngestsTheTreeAndItself,AtlasIsOrderIndependentAndRoundTrips,Support}.rs
    +-- CLI.rs, CLI/{ALowercaseSpellingIsRefused,BareInvocationHasNoVerb,EveryVerbParses,PublishTakesRootAndStore}.rs
    +-- Exchange.rs, Exchange/{Declare,Dialects,Project,Publish,Resolve,Scan,Summary,Support}.rs
    +-- GeneratedChecks.rs, GeneratedChecks/{GeneratedCompatibilityChecksCoverEveryDialect,GeneratedConformanceChecksCoverEveryExport,Support}.rs
    +-- Proposals.rs, Proposals/{EveryProposalFileProducesAReading,ExampleProposalReusesTheRestSchemaDialect,ProposalsAndReadingsPublishAndReadBack,Support}.rs
    +-- Recurse.rs, Recurse/{ConflictingDialectIsReported,ExistingAtlasNodeIsReusedAndClassified,NewExportWithUnresolvedRequirementIsReported,NewNodeWithMissingParentIsReported,NewWiringNodeIsClassifiedAsComponent,ReusingExistingArtifactsReportsReuse,SelfProvidedRequirementIsUnresolved,StoreFamilyNodeIsReusedAndClassified,Support}.rs
```

---

## Module Reference 🔬

### Atlas 🗺️

`Configuration/Source/Atlas.rs` builds the nested
`Composite::Structure::Atlas::Atlas::AtlasAtlas` graph.

| Path                                               | Role                                                                                                                                                                    |
| -------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `Configuration/Source/Atlas/Groups.rs`             | Source groups walked from the root.                                                                                                                                     |
| `Configuration/Source/Atlas/Skip.rs`               | Directories never walked.                                                                                                                                               |
| `Configuration/Source/Atlas/Walk.rs`               | Walks one directory tree into `Directory`, `File` and `Declaration` nodes.                                                                                              |
| `Configuration/Source/Atlas/Atlas_Nodes.rs`        | Scans Element `AtlasNodes.rs`/`.ts` files for semantic nodes.                                                                                                           |
| `Configuration/Source/Atlas/Atlas_Nodes_Walk.rs`   | Walks an Element tree for Atlas node files.                                                                                                                             |
| `Configuration/Source/Atlas/Node_ID.rs`            | Maps a source path to a `Land/<relative>` node id.                                                                                                                      |
| `Configuration/Source/Atlas/Assembly_Nodes.rs`     | Builds one `Element` node per assembly from the scan with `Material`, `Capability` and `Requirement` children, resolving `Requires` against other Elements' `Provides`. |
| `Configuration/Source/Atlas/Semantic.rs`           | Adds the [`Exchange`][Exchange] 🔁 catalog and Store family catalog nodes.                                                                                              |
| `Configuration/Source/Atlas/Store_Family_Nodes.rs` | Builds Store family nodes from `Store::Foundation::Family::All::Fn()`.                                                                                                  |

Groups are `Element`, `Substrate`, `Container`, `Documentation`, `Model`,
`Require`, `Script` and `Generated`. Skipped directories are `Target`, `target`,
`node_modules`, `Dependency`, `.git`, `.turbo`, `.cargo`, `dist`, `build`,
`out`, `obj` and `vendor`; hidden directories are skipped as well. The atlas
adds `Land/Self` with `ingestor` and `model` attributes.

- **Limits.** Structural plus declaration-level, not semantic: a Rust or
  TypeScript parse failure keeps the file node and skips its declarations. The
  semantic catalog covers [`Exchange`][Exchange] 🔁 dialects and exports, Store
  families and Element Atlas node files ([`Rest`][Rest] ⛱️'s Watch machine and
  [`Mountain`][Mountain] ⛰️'s Wiring graph). The atlas is in memory and rebuilt
  on every call.

### Catalog 📦

`Configuration/Source/Catalog.rs` builds the typed catalog summary in memory; no
JSON artifact is emitted.

| Path                                                   | Role                                                                            |
| ------------------------------------------------------ | ------------------------------------------------------------------------------- |
| `Configuration/Source/Catalog/Model.rs`                | Declares `Capability_Row`, `Counts`, `Custom_Row`, `Element_Row` and `Summary`. |
| `Configuration/Source/Catalog/Model/Summary.rs`        | Whole summary: counts, unresolved keys, Element rows, custom rows.              |
| `Configuration/Source/Catalog/Model/Counts.rs`         | Derived counts.                                                                 |
| `Configuration/Source/Catalog/Model/Element_Row.rs`    | One Element assembly summary.                                                   |
| `Configuration/Source/Catalog/Model/Capability_Row.rs` | One capability row (`key`, `requires`).                                         |
| `Configuration/Source/Catalog/Model/Custom_Row.rs`     | One custom dialect summary.                                                     |
| `Configuration/Source/Catalog/Relative.rs`             | Turns a declaration path into a forward-slash relative path.                    |

`Catalog::Fn` runs `Scan::Fn`, `Project::Fn`, `Dialects::All::Fn`,
`Dialects::Custom::Fn` and `Resolve::Fn`, then counts `capability` and
`material` exports, counts custom dialect operation exports, classifies each
unresolved edge as assembly or custom by the requiring export's dialect, and
builds one `Element_Row` per declaration and one `Custom_Row` per custom
dialect.

- **Limits.** Counts are derived from the rows on every call and are not pinned
  by tests; adding an assembly, material, capability, dialect operation or
  requirement edge changes the summary. The typed summary is rebuilt in memory
  on every call and no JSON artifact is emitted.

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
| `Configuration/Source/CLI/Run/Artifact/Catalog.rs`    | Prints the typed catalog summary.                                              |
| `Configuration/Source/CLI/Run/Artifact/Generation.rs` | Prints the typed generation catalog.                                           |
| `Configuration/Source/CLI/Run/Artifact/Publish.rs`    | Publishes into the Knowledge store.                                            |
| `Configuration/Source/CLI/Run/Artifact/Recurse.rs`    | Reverse-projects one proposal or all proposals.                                |

- **Limits.** The CLI prints human-readable lines and no verb writes a JSON
  artifact. `Root` owns the parser and `Verb` owns the verb set; `Run` owns
  dispatch only and does not own verb behaviour.

### Declare 📝

`Configuration/Source/Declare.rs` parses one Element's `Element_Assembly!`
source, its `DIALECT`/`EXPORTS` constants and its `NODES` constant.

| Path                                                   | Role                                                                                 |
| ------------------------------------------------------ | ------------------------------------------------------------------------------------ |
| `Configuration/Source/Declare/Contract/Declaration.rs` | `Element`, `Materials`, `Requires`, `Provides`, `Source`.                            |
| `Configuration/Source/Declare/Contract/Material.rs`    | `Name`, `Division`, `Operation`, `Input`, `Output`; typed catalog material row.      |
| `Configuration/Source/Declare/Contract/Payload.rs`     | `Operation`, `Inputs`, `Outputs`, `Requires`, `Provides`; typed catalog payload row. |
| `Configuration/Source/Declare/Dialect/Rust.rs`         | Rust `DIALECT` reader.                                                               |
| `Configuration/Source/Declare/Dialect/TypeScript.rs`   | TypeScript `DIALECT` reader.                                                         |
| `Configuration/Source/Declare/Exports/Rust.rs`         | Rust `EXPORTS` reader.                                                               |
| `Configuration/Source/Declare/Exports/TypeScript.rs`   | TypeScript `EXPORTS` reader.                                                         |
| `Configuration/Source/Declare/Payloads.rs`             | Compact `EXPORTS` grammar.                                                           |
| `Configuration/Source/Declare/Payloads/List.rs`        | Comma-separated list parser.                                                         |
| `Configuration/Source/Declare/Raw/ImplParse.rs`        | `Element_Assembly!` body parser.                                                     |
| `Configuration/Source/Declare/Raw/Material_Parse.rs`   | Five-field material tuple parser.                                                    |
| `Configuration/Source/Declare/Raw/Strings.rs`          | Bracketed string-list parser.                                                        |
| `Configuration/Source/Declare/Nodes.rs`                | `NODES` constant reader for `AtlasNodes.rs`/`.ts`.                                   |
| `Configuration/Source/Declare/TypeScript_Reexport.rs`  | `default as DIALECT`/`EXPORTS` re-export resolver.                                   |
| `Configuration/Source/Declare/TypeScript_String.rs`    | Double-quoted TypeScript string reader.                                              |

- **Limits.** Reads only the first `Element_Assembly!`, `DIALECT`, `EXPORTS` and
  `NODES` constant in one file. Does not resolve Division identifiers through
  `Composite::Vocabulary::Catalogue`. Reads source only; never compiles or
  imports the Element crate. `Contract::MaterialRow` and `Contract::PayloadRow`
  are reused by the catalog rows.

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
catalog from the [`Maintain`][Maintain] 💪🏻 registry and validates it against the
[`Exchange`][Exchange] 🔁 scan.

| Path                                                          | Role                                                       |
| ------------------------------------------------------------- | ---------------------------------------------------------- |
| `Configuration/Source/Generation/Artifact.rs`                 | Declares the artifact leaves.                              |
| `Configuration/Source/Generation/Artifact/Store.rs`           | Store path `Target/Knowledge.redb`.                        |
| `Configuration/Source/Generation/Support.rs`                  | Declares the support leaves.                               |
| `Configuration/Source/Generation/Rows.rs`                     | Decodes the published `DerivedGenerationRegistry` rows.    |
| `Configuration/Source/Generation/Model/Summary.rs`            | Counts, owner rows, generator rows, allowlisted overlaps.  |
| `Configuration/Source/Generation/Model/Counts.rs`             | Owner, generator, output, status and dialect counts.       |
| `Configuration/Source/Generation/Model/Owner_Row.rs`          | Owner row derived from the registry and scan.              |
| `Configuration/Source/Generation/Model/Generator_Row.rs`      | Generator row projected from the registry.                 |
| `Configuration/Source/Generation/Support/Output_Ok.rs`        | Output-path validation.                                    |
| `Configuration/Source/Generation/Support/Scanned_Dialects.rs` | Dialects [`Exchange`][Exchange] 🔁 scans for each Element. |

The validator requires registry schema `Land.Generation/1`, non-empty owner
names, `Root` exactly `Element/<Name>`, an existing root, a non-empty
`Provides`, at least one scanned dialect and unique owner names. Each generator
requires non-empty `ID`, `Owner`, `Producer`, `Source` and `Status`, a unique
`ID`, a known owner, a status in `Registered`/`Migrated`/`Legacy`/`Retired`, an
existing `Source` under the owner root, and structurally valid outputs. Outputs
are Land-root-relative paths with an optional `#Section` suffix; empty or parent
segments and malformed sections are refused. Output roots are not allowlisted in
Exchange: the Maintain registry rows are the single owner of the output set, so
any root the registry declares is accepted. A duplicate output is refused unless
it is in the registry `Overlaps` allowlist (projected into `Summary.Overlaps`),
and `Retired` rows skip the duplicate-output check.

- **Limits.** Reads only `Target/Knowledge.redb#DerivedGenerationRegistry`;
  missing or empty rows name `Maintain Build`/`Maintain Provenance` as the
  publisher. The typed `Generation::Model::Summary` is returned in memory and no
  JSON artifact is emitted. Output existence is not required because several
  outputs are build-time artifacts under `Target/`. Findings, the splice
  allowlist and generator discovery stay owned by [`Maintain`][Maintain] 💪🏻.

### Project 🏗️

`Configuration/Source/Project.rs` projects declarations and custom dialect
operations into `Composite::Vocabulary::Export::Export::ExportExport` records.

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

| Path                               | Role                                                                                                                                                              |
| ---------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `Configuration/Source/Library.rs`  | Crate root: module declarations and `Version` (`CARGO_PKG_VERSION`).                                                                                              |
| `Configuration/Source/Main.rs`     | Binary entry: `Hosted::CLI_Main!(CLI)`; a dispatch error prints to standard error and exits non-zero.                                                             |
| `Configuration/Source/Assembly.rs` | [`Exchange`][Exchange] 🔁's Composite assembly: five materials, requires `filesystem`, provides `exchange`.                                                       |
| `Configuration/Source/Scan.rs`     | Finds and parses every Element `Assembly.rs` (standard or `Runtime/`).                                                                                            |
| `Configuration/Build.rs`           | Emits version and build identity through `Identity::Emit::Standard::Fn`.                                                                                          |
| `Source/Template.rs`               | Index-card template (`Emoji` and `Template`), scanned by [`Maintain`][Maintain] 💪🏻's `Grammar::Template!` and compiled into [`Maintain`][Maintain] 💪🏻's registry. |
| `Cargo.toml`                       | Library and binary targets, dependencies and seven test targets.                                                                                                  |
| `Proposal/`                        | Checked-in proposal examples.                                                                                                                                     |
| `Test/`                            | 64 test files across seven targets.                                                                                                                               |

`Scan::Fn` reads `Element/<Name>/Configuration/Source/Assembly.rs` then
`<Element>/Configuration/Source/Runtime/Assembly.rs`, sorts declarations by
Element, skips an Element without an assembly, and refuses an unparsable
declaration.

---

## Data Shapes 🧾

**Export record (`Composite::Vocabulary::Export::Export::ExportExport`):**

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

**Dialect descriptor
(`Composite::Vocabulary::Dialect::Dialect::DialectDialect`):** `Name`,
`Version`, `Operations`. Assembly dialects have version `0.1` and operations
`capability` and `material`.

**Typed catalog summary
(`Exchange::Catalog::Model::Summary::ModelSummaryRowType`):** `Counts`
(assemblies 11, dialects 17, capabilities 12, materials 67, assembly exports 79,
custom dialects 6, custom dialect operations 15, exports 94, unresolved 31,
unresolved assembly 16, unresolved custom 15), `Unresolved_Keys`
(`["clock", "filesystem", "socket"]`), one `Element_Row` per Element assembly
(element, dialect, source, requires, capabilities and materials), and one
`Custom_Row` per custom dialect (owner, dialect, version, source, operations and
exports). No JSON projection is rendered.

**Typed generation summary
(`Exchange::Generation::Model::Summary::ModelSummaryRowType`):** `Counts`
(owners 3, generators 39, outputs 197, registered 16, migrated 1, legacy 22,
retired 0, dialects 4), one `Owner_Row` per registry owner (name, root,
provides, dialects and generators count) and one `Generator_Row` per registry
generator (id, owner, producer, source, status and outputs). No JSON projection
is rendered.

**Proposal and reading:** a proposal is
`Composite::Structure::Proposal::Proposal::Struct` with `ID`, `Owner`, `Title`,
`Intent`, `Dialects`, `Exports`, `Nodes`, `Constraints` and a `Digest`. A
`Reading` carries `Proposal`, `Placement`, `Reuse`, `Overlaps`, `Conflicts`,
`Additions`, `Unresolved`, `Impact`, `Checks` and a 64-character SHA-256
`Digest`.

---

## Limits and Gates 🚧

| Limit                       | Detail                                                                                                                                                                                                                                                                                                                                                                                                                                                                                               |
| --------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Standard paths only         | Reads `Configuration/Source/Assembly.rs` or `<Element>/Configuration/Source/Runtime/Assembly.rs`; `Export.rs` under `<Element>/Configuration/Source/` or `<Element>/Configuration/Source/Runtime/`; `Export.ts` under `<Element>/Source/` or `<Element>/Source/Runtime/`; `AtlasNodes.rs`/`.ts`.                                                                                                                                                                                                     |
| First declaration only      | Reads the first `Element_Assembly!`, `DIALECT`, `EXPORTS` and `NODES` in one file.                                                                                                                                                                                                                                                                                                                                                                                                                   |
| Optional custom payloads    | An operation without an `EXPORTS` record projects with empty input, output, requirement and provider lists; payloads have no separate schema or version.                                                                                                                                                                                                                                                                                                                                             |
| TypeScript payload parser   | Accepts double-quoted `export const EXPORTS = "..."` or a `default as EXPORTS` re-export whose leaf holds a double-quoted string; no template literals or escapes.                                                                                                                                                                                                                                                                                                                                   |
| Elements without assemblies | [`Cocoon`][Cocoon] 🦋, [`Sky`][Sky] 🌌, [`Wind`][Wind] 🍃 and [`Worker`][Worker] 🍩 have no `Assembly.rs`; their custom dialects project as `Composite/Dialect` operations only. [`Maintain`][Maintain] 💪🏻 declares its assembly at `Element/Maintain/MaintainDeclaration/Source/Assembly.rs`, outside the scanned paths, so it is not part of the scan. [Water][Water] 💧 is a retired VS Code parity research archive excluded from the root Cargo workspace and contributes no dialect or export. |
| Atlas scope                 | Structural plus declaration-level; semantic layers are the [`Exchange`][Exchange] 🔁 catalog, Store families and Element Atlas node files ([`Rest`][Rest] ⛱️'s Watch machine, [`Mountain`][Mountain] ⛰️'s Wiring graph).                                                                                                                                                                                                                                                                             |
| Resolution scope            | Global capability keys; versioned compatibility and host-level providers are outside this layer.                                                                                                                                                                                                                                                                                                                                                                                                     |
| Recurse scope               | Reads catalogs, exports, Store families and Element Atlas nodes, not the full file/declaration Atlas.                                                                                                                                                                                                                                                                                                                                                                                                |
| Publish scope               | Persists proposals and readings; decisions, lifecycle and owner routing are outside this layer.                                                                                                                                                                                                                                                                                                                                                                                                      |
| Generation scope            | Reads only `Target/Knowledge.redb#DerivedGenerationRegistry`; checks output path structure without a parallel root allowlist or requiring build-time `Target/` outputs to exist; the Maintain registry owns the output set; [`Maintain`][Maintain] 💪🏻 owns findings, the splice allowlist and discovery.                                                                                                                                                                                             |
| CLI output                  | Human-readable lines; `Catalog` and `Generation` print the typed summaries and no verb writes a JSON artifact.                                                                                                                                                                                                                                                                                                                                                                                       |

**Test targets:**

| Target                    | File                      | Gates                                                                                                            |
| ------------------------- | ------------------------- | ---------------------------------------------------------------------------------------------------------------- |
| `Assembly`                | `Test/Assembly.rs`        | `Element_Assembly_Test!(Exchange, "Exchange")` folds and validates [`Exchange`][Exchange] 🔁's assembly.         |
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
changing an assembly, a custom dialect or a requirement edge changes the rows.
`Test/Exchange/Summary/Catalog/CatalogSummaryReportsElementAndCustomRows.rs` and
`Test/Exchange/Summary/Generation/` assert the typed `Catalog::Fn` and
`Generation::Fn` summaries directly: the row shape, duplicate rejection,
allowlisted overlaps and validation outcomes, not derived aggregate counts; no
JSON artifact exists to compare or regenerate. After changing a declaration or
the registry, update the row assertions and the README together.

---

## Related Documentation 📖

- [Architecture.md][Architecture] - layer map, scan-to-publish flow and the
  generation catalog.
- [README.md][README] - documentation index and source map.
- [README.md][ElementREADME] - [`Exchange`][Exchange] 🔁 Element overview.
- [README.md][LandREADME] - Land overview and Element index.
- [`Maintain`][Maintain] 💪🏻 - generation registry owner.
- [`Rest`][Rest] ⛱️ - compiled VS Code tree owner.

---

**Project Maintainers:** Source Open
([Source/Open@Editor.Land](mailto:Source/Open@Editor.Land)) |
[GitHub Repository](https://github.com/CodeEditorLand/Exchange) |
[Report an Issue](https://github.com/CodeEditorLand/Exchange/issues)

---

## Reference Links 🔗

[Air]:
	https://github.com/CodeEditorLand/Air/blob/Current/Documentation/GitHub/README.md
[Cache]:
	https://github.com/CodeEditorLand/Cache/blob/Current/Documentation/GitHub/README.md
[Cocoon]:
	https://github.com/CodeEditorLand/Cocoon/blob/Current/Documentation/GitHub/README.md
[Common]:
	https://github.com/CodeEditorLand/Common/blob/Current/Documentation/GitHub/README.md
[Echo]:
	https://github.com/CodeEditorLand/Echo/blob/Current/Documentation/GitHub/README.md
[Exchange]:
	https://github.com/CodeEditorLand/Exchange/blob/Current/Documentation/GitHub/README.md
[Grove]:
	https://github.com/CodeEditorLand/Grove/blob/Current/Documentation/GitHub/README.md
[Land]: https://github.com/CodeEditorLand/Land
[Maintain]:
	https://github.com/CodeEditorLand/Maintain/blob/Current/Documentation/GitHub/README.md
[Mist]:
	https://github.com/CodeEditorLand/Mist/blob/Current/Documentation/GitHub/README.md
[Mountain]:
	https://github.com/CodeEditorLand/Mountain/blob/Current/Documentation/GitHub/README.md
[Rest]:
	https://github.com/CodeEditorLand/Rest/blob/Current/Documentation/GitHub/README.md
[SideCar]:
	https://github.com/CodeEditorLand/SideCar/blob/Current/Documentation/GitHub/README.md
[Sky]:
	https://github.com/CodeEditorLand/Sky/blob/Current/Documentation/GitHub/README.md
[Vine]:
	https://github.com/CodeEditorLand/Vine/blob/Current/Documentation/GitHub/README.md
[Wind]:
	https://github.com/CodeEditorLand/Wind/blob/Current/Documentation/GitHub/README.md
[Worker]:
	https://github.com/CodeEditorLand/Worker/blob/Current/Documentation/GitHub/README.md
[Architecture]:
	https://github.com/CodeEditorLand/Exchange/blob/Current/Documentation/GitHub/Architecture.md
[DeepDive]:
	https://github.com/CodeEditorLand/Exchange/blob/Current/Documentation/GitHub/DeepDive.md
[README]:
	https://github.com/CodeEditorLand/Exchange/blob/Current/Documentation/GitHub/README.md
[ElementREADME]:
	https://github.com/CodeEditorLand/Exchange/blob/Current/README.md
[LandREADME]: https://github.com/CodeEditorLand/Land/blob/Current/README.md
[Water]: https://github.com/CodeEditorLand/Water
