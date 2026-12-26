# [**Exchange**][Exchange] 🔁 Architecture

[`Exchange`][Exchange] 🔁 is the Element-agnostic export plane of
[`Land`][Land] 🏞️. It reads each Element's Composite assembly as source,
projects the declarations into `Composite::Vocabulary::Export::Export::Struct`
records under `<element>.assembly` dialects, resolves `Requires` against
`Provides`, and publishes the `Store::Interface::Export` family. It also
projects the derived cross-Element generation catalog from the
[Maintain][Maintain] 💪🏻 registry.

---

## Table of Contents 📑

1. [Overview](#overview)
2. [Layer Map](#layer-map)
3. [Scan and Declare](#scan-and-declare)
4. [Project and Dialects](#project-and-dialects)
5. [Resolve](#resolve)
6. [Publish](#publish)
7. [Catalog Artifact](#catalog-artifact)
8. [Generation Catalog](#generation-catalog)
9. [Atlas](#atlas)
10. [Checks](#checks)
11. [Recurse and Proposals](#recurse-and-proposals)
12. [CLI Entry Points](#cli-entry-points)
13. [Land Contracts](#land-contracts)
14. [Related Documentation](#related-documentation)

---

```mermaid
flowchart TB
    subgraph Inputs["Element source read as text (never imported)"]
        ASM["Configuration/Source/Assembly.rs<br/>Configuration/Source/Runtime/Assembly.rs"]
        EXP["Configuration/Source/Export.rs<br/>Source/Export.ts"]
        NODES["AtlasNodes.rs / AtlasNodes.ts"]
        REG["Element/Maintain/Model/Generation.json"]
    end

    subgraph Exchange["Exchange"]
        SCAN["Scan"] --> DECLARE["Declare"]
        DECLARE --> DIALECTS["Dialects"]
        DECLARE --> PROJECT["Project"]
        DIALECTS --> PROJECT
        PROJECT --> RESOLVE["Resolve"]
        PROJECT --> CATALOG["Catalog"]
        RESOLVE --> CATALOG
        DIALECTS --> CATALOG
        CATALOG --> CATJSON["Configuration/Generated/Catalog.json"]
        REG --> GENERATION["Generation"]
        DIALECTS --> GENERATION
        GENERATION --> GENJSON["Configuration/Generated/Generation.json"]
        DECLARE --> ATLAS["Atlas"]
        PROJECT --> CHECKS["Checks"]
        DIALECTS --> CHECKS
        ATLAS --> CHECKS
        PROJECT --> RECURSE["Recurse"]
        DIALECTS --> RECURSE
        ATLAS --> RECURSE
        PROJECT --> PUBLISH["Publish"]
        DIALECTS --> PUBLISH
        PUBLISH --> STORE[("Target/Knowledge.redb")]
    end

    ASM --> SCAN
    EXP --> DIALECTS
    NODES --> ATLAS
```

## Overview 📋

[`Exchange`][Exchange] 🔁 is a `Rust` library and binary. It owns declaration
parsing, projection, dialect cataloguing, requirement resolution, publication to
the Knowledge store, the catalog and generation artifacts, the structural atlas,
generated checks and proposal reverse-projection. It does not own any other
Element's crate, the generation registry, the compiled VS Code tree or the Store
schemas.

| Attribute      | Value                                                                                                                                                                                           |
| -------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Language       | `Rust`                                                                                                                                                                                          |
| Crate          | [`Exchange`][Exchange] 🔁 library (`Configuration/Source/Library.rs`) and binary (`Configuration/Source/Main.rs`)                                                                                |
| Role           | Element-agnostic export plane                                                                                                                                                                   |
| Inputs         | Element `Configuration/Source/Assembly.rs` or `<Element>/Configuration/Source/Runtime/Assembly.rs`; `Export.rs`/`Export.ts`; `AtlasNodes.rs`/`.ts`; [Maintain][Maintain] 💪🏻 generation registry |
| Projection     | `Composite::Vocabulary::Export::Export::Struct` under `<element>.assembly` and custom dialects                                                                                                  |
| Resolution     | `Requires` against `Provides`; misses reported as `(Requirer, Key)` pairs                                                                                                                       |
| Store families | `Store::Interface::Export`, `Store::Interface::Dialect`, `Store::Interface::Proposal`, `Store::Interface::Reading`                                                                              |
| Artifacts      | `Configuration/Generated/Catalog.json` and `Configuration/Generated/Generation.json`                                                                                                            |
| CLI            | [`Exchange`][Exchange] 🔁 with ten PascalCase verbs; bare invocation runs `Summary`                                                                                                              |
| Build          | `Configuration/Build.rs`; Land builds are single-Variant via `Maintain Build --Variant <name>`                                                                                                  |

> [!IMPORTANT]
>
> [`Exchange`][Exchange] 🔁 never imports another Element's crate. Every Element
> declaration is read as source text, so a new Element can be scanned without
> adding a dependency to the [Exchange][Exchange] 🔁 manifest.

---

## Layer Map 🏗️

| Layer     | Modules                                     | Responsibility                                                          |
| --------- | ------------------------------------------- | ----------------------------------------------------------------------- |
| Entry     | `Library.rs`, `Main.rs`, `CLI/`             | Crate root, binary entry, parser tree and dispatch.                     |
| Ingest    | `Scan.rs`, `Declare.rs`, `Atlas.rs`         | Read Element declarations and build the structural/declaration atlas.   |
| Catalog   | `Dialects.rs`, `Project.rs`, `Resolve.rs`   | Build the dialect catalog, project exports and resolve requirements.    |
| Artifact  | `Catalog.rs`, `Generation.rs`, `Publish.rs` | Render the catalog and generation JSON; publish to the Knowledge store. |
| Analysis  | `Checks.rs`, `Recurse.rs`                   | Generate checks and reverse-project proposals.                          |
| Authoring | `Proposal/`, `Source/Template.rs`           | Checked-in proposal examples and the Element index-card template.       |

```mermaid
sequenceDiagram
    participant Root as Land root
    participant Scan
    participant Declare
    participant Project
    participant Dialects
    participant Resolve
    participant Publish
    participant Store as Knowledge store

    Root->>Scan: read Element/*/Configuration/Source/Assembly.rs
    Scan->>Declare: parse Element_Assembly!
    Declare->>Project: declarations
    Root->>Dialects: read Export.rs / Export.ts
    Dialects->>Project: dialect catalog
    Project->>Project: sort by ID, refuse duplicate IDs, check dialect operations
    Project->>Resolve: export records
    Resolve->>Resolve: match Requires against other exports' Provides
    Project->>Publish: export records
    Dialects->>Publish: dialect descriptors
    Publish->>Store: Export and Dialect families
```

**Source tree:**

```text
Configuration/
+-- Build.rs
+-- Generated/
|   +-- Catalog.json
|   +-- Generation.json
+-- Source/
    +-- Library.rs
    +-- Main.rs
    +-- Assembly.rs
    +-- Scan.rs
    +-- Declare.rs
    |   +-- Contract/{Declaration,Material,Payload}.rs
    |   +-- Dialect/{Rust,TypeScript}.rs
    |   +-- Exports/{Rust,TypeScript}.rs
    |   +-- Raw/{ImplParse,Material_Parse,Strings}.rs
    |   +-- Payloads/List.rs
    |   +-- Nodes.rs, Payloads.rs, Raw.rs
    |   +-- TypeScript_Reexport.rs, TypeScript_String.rs
    +-- Dialects.rs
    |   +-- All.rs, Check.rs, Custom.rs, CustomDialect.rs
    |   +-- Name.rs, Operations.rs, Version.rs
    +-- Project.rs
    |   +-- Version.rs
    +-- Resolve.rs
    |   +-- Link.rs, Resolution.rs, Resolution/Unresolved_Keys.rs
    +-- Publish.rs
    |   +-- Dialects.rs, Proposals.rs, Readings.rs
    +-- Catalog.rs
    |   +-- JSON.rs, Json/Document.rs, Write.rs, Generated.rs, Relative.rs
    |   +-- Layout/{Render,Formatter,Inline,Inline_Strings,Inline_Rows}.rs
    |   +-- Layout/Formatter/ImplFormatter.rs
    |   +-- Layout/Inline/{Active,Depth,ImplSerialize}.rs
    |   +-- Model/{Summary,Counts,Element_Row,Capability_Row,Custom_Row}.rs
    +-- Generation.rs
    |   +-- Artifact.rs, Artifact/{Generated,Registry,Write}.rs
    |   +-- JSON.rs, Json/Document.rs
    |   +-- Ledger.rs, Ledger/{Owner,Row}.rs
    |   +-- Model/{Summary,Counts,Owner_Row,Generator_Row}.rs
    |   +-- Support/{Output_Ok,Scanned_Dialects}.rs
    +-- Atlas.rs
    |   +-- Atlas_Nodes.rs, Atlas_Nodes_Walk.rs, Groups.rs, Node_ID.rs
    |   +-- Semantic.rs, Skip.rs, Store_Family_Nodes.rs, Walk.rs
    +-- Checks.rs
    |   +-- Atlas.rs, Atlas/{Atlas_Check,Atlas_Checks,Atlas_Coverage}.rs
    |   +-- Compatibility.rs, Compatibility/{Compatibility_Check,Dialect_Compatibility,Expected}.rs
    |   +-- Conformance.rs, Conformance/{Conformance_Check,Coverage,Export_Conformance}.rs
    +-- Recurse.rs
    |   +-- Classify.rs, Proposals.rs, Read_All.rs, Reading.rs, Reading/Text.rs
    +-- CLI.rs
        +-- Root.rs, Run.rs, Verb.rs, Version.rs
        +-- Run/Current.rs, Run/Summary.rs, Run/Inspect.rs, Run/Artifact.rs
        +-- Run/Inspect/{Atlas,Dialects,Project,Resolve,Scan}.rs
        +-- Run/Artifact/{Catalog,Generation,Publish,Recurse}.rs
```

---

## Scan and Declare 🔍

`Scan::Fn(<Root>)` walks `Element/<Name>/Configuration/Source/Assembly.rs`, then
`<Element>/Configuration/Source/Runtime/Assembly.rs`, and parses the first
`Element_Assembly!` invocation with `syn`. Declarations are sorted by Element.
An Element without an `Assembly.rs` is skipped rather than invented, and an
unparsable declaration in any Element that has one is refused. The scan reads
source only; it never compiles or imports the Element crate.

Twelve Elements declare an assembly: [Air][Air] 🪁, [Cache][Cache] 📦,
[Common][Common] 🧑🏻‍🏭 (under
`<Element>/Configuration/Source/Runtime/Assembly.rs`), [Echo][Echo] 📣,
[Exchange][Exchange] 🔁, [Grove][Grove] 🌳, [Maintain][Maintain] 💪🏻,
[Mist][Mist] 🌫️, [Mountain][Mountain] ⛰️, [Rest][Rest] ⛱️, [SideCar][SideCar] 🚃
and [Vine][Vine] 🌿. [Cocoon][Cocoon] 🦋, [Sky][Sky] 🌌, [Water][Water] 💧,
[Wind][Wind] 🍃 and Worker declare no `Assembly.rs`; their custom dialects are
read from `Export.ts` or `Export.rs`.

**[Exchange][Exchange] 🔁's own assembly (`Configuration/Source/Assembly.rs`):**

```rust
Compositional::Element_Assembly! {
	Name: "Exchange",

	Materials: [
		("Catalog", Formation, "Resolve", "exports", "catalog"),

		("Registry", Archive, "Index", "records", "index"),

		("Resolver", Formation, "Resolve", "requires", "providers"),

		("Projector", Notation, "Encode", "records", "views"),

		("Verifier", Evidence, "Verify", "records", "verdict")
	],

	Requires: ["filesystem"],

	Provides: ["exchange"],
}
```

The declaration parser accepts `Name`, `Materials`, `Requires` and `Provides`;
an unknown or missing key is refused. Each material is a five-field tuple
`("Name", Division, "Operation", "Input", "Output")`. `Declare::Fn` reads only
the first `Element_Assembly!` invocation in one file, and the `DIALECT` and
`EXPORTS` readers read only the first constant of each name.

> [!NOTE]
>
> Custom dialect declarations are read from
> `<Element>/Configuration/Source/Export.rs`,
> `<Element>/Configuration/Source/Runtime/Export.rs`,
> `<Element>/Source/Export.ts` or `<Element>/Source/Runtime/Export.ts`. A Rust
> declaration is a string literal or a decomposed `pub mod DIALECT;` /
> `pub mod EXPORTS;` pair. A TypeScript declaration is a double-quoted string or
> a `default as DIALECT` re-export whose leaf holds the string.

---

## Project and Dialects 🧩

Each `Provides` key becomes one `capability` operation of the Element's
`<element-lowercase>.assembly` dialect; each material becomes one `material`
operation; each custom dialect operation becomes one `Composite/Dialect` record.
The assembly dialect version is `0.1` with operations `capability` and
`material`; the projected assembly record version is `0.0.1`.

| Source           | Operation      | ID                    | Schema                   | Version         | Inputs    | Outputs    | Requires            | Provides  |
| ---------------- | -------------- | --------------------- | ------------------------ | --------------- | --------- | ---------- | ------------------- | --------- |
| `Provides` key   | `capability`   | `<Element>/<Key>`     | `Composite/Assembly`     | `0.0.1`         | empty     | empty      | assembly `Requires` | `[Key]`   |
| material         | `material`     | `<Element>/<Name>`    | `<Division>/<Operation>` | `0.0.1`         | `[Input]` | `[Output]` | empty               | empty     |
| custom operation | operation name | `<Owner>/<Operation>` | `Composite/Dialect`      | dialect version | `EXPORTS` | `EXPORTS`  | `EXPORTS`           | `EXPORTS` |

Records are sorted by `ID`, duplicate IDs are refused, and every record is
checked against the dialect catalog by `Dialects::Check::Fn`: the record must
name a known dialect and an operation that dialect declares, and every dialect
descriptor must pass its own check.

**Custom dialect `DIALECT` and `EXPORTS` grammar:**

```text
DIALECT: name@version|op1,op2,...
EXPORTS: operation|inputs|outputs|requires|provides;operation|...
```

`EXPORTS` is optional; an operation without a record projects with empty input,
output, requirement and provider lists. Records are separated by `;`, fields by
`|`, and list entries by `,`. A record must have exactly five fields; an empty
record, an empty operation, an operation with whitespace or a comma, a repeated
operation, an empty list entry or a repeated list entry is refused. Tokens are
trimmed around fields and commas.

The catalog has 19 dialects covering all 17 Elements: 12 assembly dialects plus
7 custom dialects (`rest.schema`, `common.contract`, `water.parity`,
`cocoon.ext-host`, `sky.workbench`, `wind.ui`, `worker.task`). Duplicate dialect
names are refused.

---

## Resolve 🔗

`Resolve::Fn(<Exports>)` collects every `Provides` key and its provider export
IDs, then matches every `Requires` key against the providers of all other
exports. An export is never resolved against its own `Provides`. A match becomes
a `Link::Struct { Requirer, Key, Providers }`; a miss becomes an `Unresolved`
pair `(Requirer, Key)`. `Unresolved_Keys` returns the distinct missing keys,
sorted.

At the checked-in tree the resolution reports 0 resolved edges and 35 unresolved
edges (17 from assembly exports and 18 from custom dialect operations) across
the three host keys `clock`, `filesystem` and `socket`. The resolver treats
every provided key as a global capability; versioned compatibility and
host-level providers are outside this layer.

---

## Publish 📤

`Publish` writes records into one Knowledge store and returns the row count per
family. `Store::Interface::Export::Write` and `Store::Interface::Dialect::Write`
validate each row and its digest; a refused row fails the whole write.

| Family                       | Writer                   | Conversion                                                                                              |
| ---------------------------- | ------------------------ | ------------------------------------------------------------------------------------------------------- |
| `Store::Interface::Export`   | `Publish::Fn`            | `Store::Interface::Export::From_Export::Fn` from `Composite::Vocabulary::Export::Export::Struct`        |
| `Store::Interface::Dialect`  | `Publish::Dialects::Fn`  | `Store::Interface::Dialect::From_Dialect::Fn` from `Composite::Vocabulary::Dialect::Dialect::Struct`    |
| `Store::Interface::Proposal` | `Publish::Proposals::Fn` | `Store::Interface::Proposal::From_Proposal::Fn` from `Composite::Structure::Proposal::Proposal::Struct` |
| `Store::Interface::Reading`  | `Publish::Readings::Fn`  | `Store::Interface::Reading::New::Fn` from each Recurse reading                                          |

`Exchange Publish --Root <Land>` scans, projects, builds the dialect catalog,
checks the exports against it, then publishes dialects, exports, proposals and
readings. `--Store` defaults to `<Root>/Target/Knowledge.redb`. Publish performs
one write per family and does not run `Resolve`; callers run `Resolve` when they
want the report.

---

## Catalog Artifact 📦

`Catalog::Fn(<Root>)` runs the scan, projection, dialect catalog and resolution,
then derives every count and row. It emits
`Configuration/Generated/Catalog.json` with schema `Exchange/Catalog` and
version `1`.

| Count                     | Value | Meaning                                          |
| ------------------------- | ----- | ------------------------------------------------ |
| `assemblies`              | 12    | Element assemblies with an `Assembly.rs`.        |
| `dialects`                | 19    | Assembly plus custom dialects.                   |
| `capabilities`            | 13    | Projected `capability` exports.                  |
| `materials`               | 79    | Projected `material` exports.                    |
| `assemblyExports`         | 92    | `capability` plus `material` exports.            |
| `customDialects`          | 7     | Custom `Export.rs`/`Export.ts` dialects.         |
| `customDialectOperations` | 18    | Projected custom dialect operation exports.      |
| `exports`                 | 110   | Every projected export.                          |
| `unresolved`              | 35    | Every unresolved requirement edge.               |
| `unresolvedAssembly`      | 17    | Unresolved edges from assembly exports.          |
| `unresolvedCustom`        | 18    | Unresolved edges from custom dialect operations. |

The document also carries `unresolvedKeys`
(`["clock", "filesystem", "socket"]`), one row per Element assembly sorted by
Element, and one row per custom dialect sorted by dialect name. An Element row
carries `element`, `dialect`, `source`, `requires`, `capabilities` (`key`,
`requires`) and `materials` (`name`, `division`, `operation`, `input`,
`output`). A custom row carries `owner`, `dialect`, `version`, `source`,
`operations` and `exports` (`operation`, `inputs`, `outputs`, `requires`,
`provides`). Source paths are rendered relative to the Land root with forward
slashes.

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
	]
}
```

The renderer uses one shared layout (`Catalog::Layout::Render::Fn`) with
two-space indentation, inline scalar arrays and inline flat row objects, and
ends with a newline. `Catalog::Write::Fn` refreshes the checked-in file only
when the rendered bytes differ. `Test/Exchange/Summary/Catalog/` pins the counts
and rows and compares the checked-in file with the live rendering.

---

## Generation Catalog 🧬

`Generation::Fn(<Root>)` reads the [Maintain][Maintain] 💪🏻 registry at
`Element/Maintain/Model/Generation.json` as data, requires schema
`Land.Generation/1`, validates it against the [Exchange][Exchange] 🔁 assembly
and custom dialect scan, and derives `Configuration/Generated/Generation.json`
with schema `Exchange/Generation` and version `1`. [Exchange][Exchange] 🔁 never
imports [Maintain][Maintain] 💪🏻 and keeps no second generator list.

**Validation gates:**

- Owner `Name` is non-empty, `Root` is exactly `Element/<Name>`, the root
  directory exists, `Provides` is non-empty, and the owner has at least one
  scanned assembly or custom dialect.
- Owner names are unique; generator IDs are unique.
- Generator `ID`, `Owner`, `Producer`, `Source` and `Status` are non-empty.
- Generator `Owner` names a declared owner; `Status` is `Registered`,
  `Migrated`, `Legacy` or `Retired`; `Source` exists and is under the owner
  root.
- Each output is a Land-root-relative path under `Element/<Element>/` or
  `Target/`, with an optional `#Section` suffix; empty segments, `.` and `..`
  segments, a leading `/`, backslashes, an unknown Element and a malformed
  section are refused.
- A duplicate output is refused unless the registry `Overlaps` allowlist
  contains it; `Retired` rows skip the duplicate-output check.

**Owner rows** are sorted by name and carry `name`, `root`, `provides`, the
owner's scanned `dialects` and its `generators` count. **Generator rows** are
sorted by id and carry `id`, `owner`, `producer`, `source`, `status` and
`outputs`. Counts cover owners, generators, outputs, the four statuses and the
owner dialects.

| Count        | Value |
| ------------ | ----- |
| `owners`     | 4     |
| `generators` | 31    |
| `outputs`    | 87    |
| `registered` | 4     |
| `migrated`   | 1     |
| `legacy`     | 26    |
| `retired`    | 0     |
| `dialects`   | 5     |

The 4 owners are [Common][Common] 🧑🏻‍🏭, [Exchange][Exchange] 🔁,
[Maintain][Maintain] 💪🏻 and [Water][Water] 💧.
`Test/Exchange/Summary/Generation/` pins these counts and rows, compares the
checked-in file with the live rendering, and exercises refusal of duplicate ids,
duplicate outputs, unknown owners, foreign outputs and unknown statuses.

---

## Atlas 🗺️

`Atlas::Fn(<Root>)` walks the source groups `Element`, `Substrate`, `Container`,
`Documentation`, `Model`, `Require`, `Script` and `Generated`, skipping hidden
directories and `Target`, `target`, `node_modules`, `Dependency`, `.git`,
`.turbo`, `.cargo`, `dist`, `build`, `out`, `obj` and `vendor`. It emits
`Directory`, `File` and parsed `Declaration` nodes; declaration nodes exist for
Rust and TypeScript/JavaScript source files and carry `kind`, `language` and
`name` attributes. A Rust/TypeScript parse failure keeps the file node and skips
its declarations.

Element `AtlasNodes.rs` or `AtlasNodes.ts` files add semantic nodes from their
`NODES` constant, with the file node as the root parent. [Exchange][Exchange] 🔁
adds its dialect/export catalog under `Land/Element/Exchange/Catalog` (dialects,
operations and exports with their attributes), the Store family catalog under
`Land/Substrate/Store/Catalog` from `Store::Foundation::Family::All::Fn()`, and
the `Land/Self` node. The atlas is derived from the current tree on every call
and refuses duplicate ids or missing parents. `Test/Atlas/` checks the tree,
[Exchange][Exchange] 🔁's self-representation, the catalog and semantic nodes,
and the generated atlas checks.

---

## Checks ✅

`Checks` generates checks from the current codebase in memory; no test file is
written and no store is opened.

- `Compatibility::Dialect_Compatibility::Fn` produces four checks per dialect:
  self, minor bump, patch bump and major bump. `Compatibility::Expected::Fn`
  computes the independent expectation: different major versions are
  incompatible; a different minor requires the provider's minor to be greater;
  equal minors require the provider's patch to be greater than or equal to the
  consumer's.
- `Conformance::Export_Conformance::Fn` produces one check per export carrying
  its id, dialect and operation. `Conformance::Coverage::Fn` verifies four
  compatibility checks per dialect and one conformance check per export.
- `Atlas::Atlas_Checks::Fn` produces one check per atlas node carrying its id,
  parent and depth; `Atlas::Atlas_Coverage::Fn` verifies node coverage, parent
  resolution and depth bounds.

---

## Recurse and Proposals ↩️

`Recurse::Fn(<Proposal>, <Root>)` compares a proposal's dialects, exports and
Atlas nodes with the current dialect catalog, projected exports, Element Atlas
nodes and Store family nodes. It classifies the placement and lists reused,
overlapping, conflicting, new and unresolved artifacts, impacted existing
artifacts, generated checks and a SHA-256 reading digest.

**Proposal format:**

```text
Proposal|<id>|<owner>|<title>
Intent|<what the idea is for>
Dialect|<name>@<version>|<ops>
Export|<Composite::Vocabulary::Export::Export::Struct text>
Node|<Composite::Structure::Atlas::Node::Struct text>
Constraint|<free-form constraint>
```

The placement classifier returns one of `state-machine`, `mlir-component`,
`store-family`, `mlir-guard`, `element`, `substrate` or `keep-local`. A
`Reading` carries `Proposal`, `Placement`, `Reuse`, `Overlaps`, `Conflicts`,
`Additions`, `Unresolved`, `Impact`, `Checks` and `Digest`; its canonical text
is one `Label|value` line per field and check.

`Recurse::Proposals::Fn(<Root>)` reads every `Proposal/*.proposal` file sorted
by id and refuses duplicate ids; `Recurse::Read_All::Fn(<Root>)` returns one
reading per proposal. The checked-in examples are `Proposal/Example.proposal`,
`Proposal/Family.proposal`, `Proposal/StateMachine.proposal` and
`Proposal/Wiring.proposal`, covering the `mlir-guard`, `state-machine`,
`mlir-component` and `store-family` placements. `Exchange Recurse` prints one
proposal with `--Proposal <file>` or every proposal without it. `Publish` also
writes proposals and readings to `Store::Interface::Proposal` and
`Store::Interface::Reading`.

---

## CLI Entry Points 💻

`CLI::Root::Struct` is the clap root parser named [`Exchange`][Exchange] 🔁 with
one optional subcommand. `CLI::Verb::Enum` is the closed verb set; every
spelling is PascalCase and a lowercase spelling is refused. `CLI::Run::Fn`
matches every variant and dispatches to the library module; a bare invocation
dispatches `Summary`. `CLI::Version::Identity` is a compile-time constant from
`LAND_BUILD_IDENTITY` when the build emitted it, otherwise `CARGO_PKG_VERSION`.

| Verb         | Flags                  | Handler                              |
| ------------ | ---------------------- | ------------------------------------ |
| `Scan`       | `--Root`               | `CLI::Run::Inspect::Scan::Fn`        |
| `Project`    | `--Root`               | `CLI::Run::Inspect::Project::Fn`     |
| `Dialects`   | `--Root`               | `CLI::Run::Inspect::Dialects::Fn`    |
| `Atlas`      | `--Root`               | `CLI::Run::Inspect::Atlas::Fn`       |
| `Recurse`    | `--Proposal`, `--Root` | `CLI::Run::Artifact::Recurse::Fn`    |
| `Resolve`    | `--Root`               | `CLI::Run::Inspect::Resolve::Fn`     |
| `Publish`    | `--Root`, `--Store`    | `CLI::Run::Artifact::Publish::Fn`    |
| `Catalog`    | `--Root`               | `CLI::Run::Artifact::Catalog::Fn`    |
| `Generation` | `--Root`               | `CLI::Run::Artifact::Generation::Fn` |
| `Summary`    | `--Root`               | `CLI::Run::Summary::Fn`              |

Every flag accepts its lowercase alias (`--root`, `--proposal`, `--store`).
`--Root` defaults to the process current directory. `Publish` defaults `--Store`
to `<Root>/Target/Knowledge.redb`. A dispatch error prints to standard error and
exits non-zero.

---

## Land Contracts 🌐

- Land has 17 Elements. [Rest][Rest] ⛱️ owns the compiled VS Code tree; there is
  no Output Element.
- Telemetry is OTLP-only and dev-opt-in; span timestamps are Unix-epoch
  nanoseconds. [Exchange][Exchange] 🔁 carries no telemetry code.
- Builds select a shell variant through `Maintain Build --Variant <name>` or a
  profile through `Maintain Build --Profile <name>`; each Element keeps its own
  build/smoke scripts (`prepublishOnly.sh`, and `Run.sh` where present), and
  [Exchange][Exchange] 🔁 carries none.
- The [Vine][Vine] 🌿 gRPC contract is loopback-only, token-authenticated and
  optionally TLS-wrapped; [Exchange][Exchange] 🔁 does not link [Vine][Vine] 🌿.

---

## Related Documentation 📖

- [DeepDive.md](./DeepDive.md) - module contracts, data shapes and gates.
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
