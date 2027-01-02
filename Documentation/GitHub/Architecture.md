# [**Exchange**][Exchange] 🔁 Architecture

[`Exchange`][Exchange] 🔁 is the Element-agnostic export plane of
[Land][Land] 🏞️. It reads each Element's Composite assembly as source, projects
the declarations into `Composite::Vocabulary::Export::Export::ExportExport`
records under `<element>.assembly` dialects, resolves `Requires` against
`Provides`, and publishes the `Store::Interface::Exchange::Export` family. It also
projects the derived cross-Element generation catalog from the
[`Maintain`][Maintain] 💪🏻 registry.

---

## Table of Contents 📑

1. [Overview](#overview)
2. [Layer Map](#layer-map)
3. [Scan and Declare](#scan-and-declare)
4. [Project and Dialects](#project-and-dialects)
5. [Resolve](#resolve)
6. [Publish](#publish)
7. [Catalog Summary](#catalog-summary)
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
        ASM["<Element>/Configuration/Source/Assembly.rs<br/><Element>/Configuration/Source/Runtime/Assembly.rs"]
        EXP["<Element>/Configuration/Source/Export.rs<br/><Element>/Source/Export.ts"]
        NODES["AtlasNodes.rs / AtlasNodes.ts"]
        REG["Target/Knowledge.redb#DerivedGenerationRegistry"]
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
        REG --> GENERATION["Generation"]
        DIALECTS --> GENERATION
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
the Knowledge store, the typed catalog and generation summaries, the structural
atlas, generated checks and proposal reverse-projection. It does not own any
other Element's crate, the generation registry, the compiled VS Code tree or the
Store schemas.

| Attribute      | Value                                                                                                                                                                                             |
| -------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Language       | `Rust`                                                                                                                                                                                            |
| Crate          | [`Exchange`][Exchange] 🔁 library (`Configuration/Source/Library.rs`) and binary (`Configuration/Source/Main.rs`)                                                                                 |
| Role           | Element-agnostic export plane                                                                                                                                                                     |
| Inputs         | Element `Configuration/Source/Assembly.rs` or `<Element>/Configuration/Source/Runtime/Assembly.rs`; `Export.rs`/`Export.ts`; `AtlasNodes.rs`/`.ts`; [`Maintain`][Maintain] 💪🏻 generation registry |
| Projection     | `Composite::Vocabulary::Export::Export::ExportExport` under `<element>.assembly` and custom dialects                                                                                              |
| Resolution     | `Requires` against `Provides`; misses reported as `(Requirer, Key)` pairs                                                                                                                         |
| Store families | `Store::Interface::Exchange::Export`, `Store::Interface::Exchange::Dialect`, `Store::Interface::Exchange::Proposal`, `Store::Interface::Exchange::Reading`                                                                                |
| Artifacts      | None; the typed `Catalog::Model::Summary` and `Generation::Model::Summary` are returned in memory                                                                                                 |
| CLI            | [`Exchange`][Exchange] 🔁 with ten PascalCase verbs; bare invocation runs `Summary`                                                                                                               |
| Build          | `Configuration/Build.rs`; Land builds are single-Variant via `Maintain Build --Variant <name>`                                                                                                    |

> [!IMPORTANT]
>
> [`Exchange`][Exchange] 🔁 never imports another Element's crate. Every Element
> declaration is read as source text, so a new Element can be scanned without
> adding a dependency to the [`Exchange`][Exchange] 🔁 manifest.

---

## Layer Map 🏗️

| Layer     | Modules                                     | Responsibility                                                                     |
| --------- | ------------------------------------------- | ---------------------------------------------------------------------------------- |
| Entry     | `Library.rs`, `Main.rs`, `CLI/`             | Crate root, binary entry, parser tree and dispatch.                                |
| Ingest    | `Scan.rs`, `Declare.rs`, `Atlas.rs`         | Read Element declarations and build the structural/declaration atlas.              |
| Catalog   | `Dialects.rs`, `Project.rs`, `Resolve.rs`   | Build the dialect catalog, project exports and resolve requirements.               |
| Artifact  | `Catalog.rs`, `Generation.rs`, `Publish.rs` | Derive the typed catalog and generation summaries; publish to the Knowledge store. |
| Analysis  | `Checks.rs`, `Recurse.rs`                   | Generate checks and reverse-project proposals.                                     |
| Authoring | `Proposal/`, `Source/Template.rs`           | Checked-in proposal examples and the Element index-card template.                  |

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
    |   +-- Relative.rs
    |   +-- Model/{Summary,Counts,Element_Row,Capability_Row,Custom_Row}.rs
    +-- Generation.rs
    |   +-- Artifact.rs, Artifact/Registry.rs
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

Ten Elements declare an assembly at the standard
`Configuration/Source/Assembly.rs` path: [`Air`][Air] 🪁, [`Cache`][Cache] 📦,
[`Echo`][Echo] 📣, [`Exchange`][Exchange] 🔁, [`Grove`][Grove] 🌳,
[`Mist`][Mist] 🌫️, [`Mountain`][Mountain] ⛰️, [`Rest`][Rest] ⛱️,
[`SideCar`][SideCar] 🚃 and [`Vine`][Vine] 🌿. [`Common`][Common] 🧑🏻‍🏭 declares
its assembly at `Element/Common/Configuration/Source/Runtime/Assembly.rs`, the
`Runtime/` category path the scan also reads, so the scan finds eleven
assemblies in total.

[Water][Water] 💧 is a retired VS Code parity research archive excluded from the
root Cargo workspace; it has no assembly or dialect.

[`Maintain`][Maintain] 💪🏻 declares its assembly at
`Element/Maintain/MaintainDeclaration/Source/Assembly.rs`, which is outside the
paths the scan reads; the Maintain declaration therefore does not appear in the
scan.

[`Cocoon`][Cocoon] 🦋, [`Sky`][Sky] 🌌, [`Wind`][Wind] 🍃 and
[`Worker`][Worker] 🍩 declare no `Assembly.rs`; their custom dialects are read
from `Export.ts`. [Water][Water] 💧 is a retired research archive and
contributes no dialect or export.

**Exchange's own assembly (`Configuration/Source/Assembly.rs`):**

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

The catalog has 17 dialects covering 15 of the 17 Elements: 11 assembly dialects
plus 6 custom dialects (`rest.schema`, `common.contract`, `cocoon.ext-host`,
`sky.workbench`, `wind.ui`, `worker.task`). Duplicate dialect names are refused.

---

## Resolve 🔗

`Resolve::Fn(<Exports>)` collects every `Provides` key and its provider export
IDs, then matches every `Requires` key against the providers of all other
exports. An export is never resolved against its own `Provides`. A match becomes
a `Link::ResolveLinkRow { Requirer, Key, Providers }`; a miss becomes an
`Unresolved` pair `(Requirer, Key)`. `Unresolved_Keys` returns the distinct
missing keys, sorted.

At the checked-in tree the resolution reports 0 resolved edges and 31 unresolved
edges (16 from assembly exports and 15 from custom dialect operations) across
the three host keys `clock`, `filesystem` and `socket`. The resolver treats
every provided key as a global capability; versioned compatibility and
host-level providers are outside this layer.

---

## Publish 📤

`Publish` writes records into one Knowledge store and returns the row count per
family. `Store::Interface::Exchange::Export::Write` and `Store::Interface::Exchange::Dialect::Write`
validate each row and its digest; a refused row fails the whole write.

| Family                       | Writer                   | Conversion                                                                                                   |
| ---------------------------- | ------------------------ | ------------------------------------------------------------------------------------------------------------ |
| `Store::Interface::Exchange::Export`   | `Publish::Fn`            | `Store::Interface::Exchange::Export::From_Export::Fn` from `Composite::Vocabulary::Export::Export::ExportExport`       |
| `Store::Interface::Exchange::Dialect`  | `Publish::Dialects::Fn`  | `Store::Interface::Exchange::Dialect::From_Dialect::Fn` from `Composite::Vocabulary::Dialect::Dialect::DialectDialect` |
| `Store::Interface::Exchange::Proposal` | `Publish::Proposals::Fn` | `Store::Interface::Exchange::Proposal::From_Proposal::Fn` from `Composite::Structure::Proposal::Proposal::Struct`      |
| `Store::Interface::Exchange::Reading`  | `Publish::Readings::Fn`  | `Store::Interface::Exchange::Reading::New::Fn` from each Recurse reading                                               |

`Exchange Publish --Root <Land>` scans, projects, builds the dialect catalog,
checks the exports against it, then publishes dialects, exports, proposals and
readings. `--Store` defaults to `<Root>/Target/Knowledge.redb`. Publish performs
one write per family and does not run `Resolve`; callers run `Resolve` when they
want the report.

---

## Catalog Summary 📦

`Catalog::Fn(<Root>)` runs the scan, projection, dialect catalog and resolution,
then derives every count and row into the typed `Catalog::Model::Summary` in
memory. No JSON artifact is emitted.

| Count                     | Value | Meaning                                          |
| ------------------------- | ----- | ------------------------------------------------ |
| `assemblies`              | 11    | Element assemblies with an `Assembly.rs`.        |
| `dialects`                | 17    | Assembly plus custom dialects.                   |
| `capabilities`            | 12    | Projected `capability` exports.                  |
| `materials`               | 67    | Projected `material` exports.                    |
| `assemblyExports`         | 79    | `capability` plus `material` exports.            |
| `customDialects`          | 6     | Custom `Export.rs`/`Export.ts` dialects.         |
| `customDialectOperations` | 15    | Projected custom dialect operation exports.      |
| `exports`                 | 94    | Every projected export.                          |
| `unresolved`              | 31    | Every unresolved requirement edge.               |
| `unresolvedAssembly`      | 16    | Unresolved edges from assembly exports.          |
| `unresolvedCustom`        | 15    | Unresolved edges from custom dialect operations. |

The summary also carries `Unresolved_Keys`
(`["clock", "filesystem", "socket"]`), one row per Element assembly sorted by
Element, and one row per custom dialect sorted by dialect name. An Element row
carries `Element`, `Dialect`, `Source`, `Requires`, `Capabilities` (`Key`,
`Requires`) and `Materials` (`Name`, `Division`, `Operation`, `Input`,
`Output`). A custom row carries `Owner`, `Dialect`, `Version`, `Source`,
`Operations` and `Exports` (`Operation`, `Inputs`, `Outputs`, `Requires`,
`Provides`). Source paths are relative to the Land root with forward slashes.
`Test/Exchange/Summary/Catalog/` asserts the row shape and resolved rows of the
typed summary rather than pinning derived aggregate counts.

---

## Generation Catalog 🧬

`Generation::Fn(<Root>)` reads the [`Maintain`][Maintain] 💪🏻 registry's
published `Target/Knowledge.redb#DerivedGenerationRegistry` rows as typed data,
requires schema `Land.Generation/1`, validates them against the
[`Exchange`][Exchange] 🔁 assembly and custom dialect scan, and returns the
typed `Generation::Model::Summary` in memory; no JSON artifact is emitted.
[`Exchange`][Exchange] 🔁 never imports [`Maintain`][Maintain] 💪🏻 and keeps no
second generator list.

**Validation gates:**

- Owner `Name` is non-empty, `Root` is exactly `Element/<Name>`, the root
  directory exists, `Provides` is non-empty, and the owner has at least one
  scanned assembly or custom dialect.
- Owner names are unique; generator IDs are unique.
- Generator `ID`, `Owner`, `Producer`, `Source` and `Status` are non-empty.
- Generator `Owner` names a declared owner; `Status` is `Registered`,
  `Migrated`, `Legacy` or `Retired`; `Source` exists and is under the owner
  root.
- Each output is a structurally valid Land-root-relative path with an optional
  `#Section` suffix; empty segments, `.` and `..` segments, a leading `/`,
  backslashes and a malformed section are refused. Output roots are not
  allowlisted in Exchange: the Maintain registry rows are the single owner of
  the output set, so any root the registry declares (including `Substrate/`,
  `.config/` and single-segment files) is accepted.
- A duplicate output is refused unless the registry `Overlaps` allowlist
  contains it (projected into `Summary.Overlaps`); `Retired` rows skip the
  duplicate-output check.

**Owner rows** are sorted by name and carry `name`, `root`, `provides`, the
owner's scanned `dialects` and its `generators` count. **Generator rows** are
sorted by id and carry `id`, `owner`, `producer`, `source`, `status` and
`outputs`. `Overlaps` carries the registry's allowlisted duplicate output paths.
Counts cover owners, generators, outputs, the four statuses and the owner
dialects.

| Count        | Value |
| ------------ | ----- |
| `owners`     | 3     |
| `generators` | 39    |
| `outputs`    | 197   |
| `registered` | 16    |
| `migrated`   | 1     |
| `legacy`     | 22    |
| `retired`    | 0     |
| `dialects`   | 4     |

The 3 owners are [`Common`][Common] 🧑🏻‍🏭, [`Exchange`][Exchange] 🔁 and
[`Maintain`][Maintain] 💪🏻. `Test/Exchange/Summary/Generation/` asserts the
validation, duplicate checks and row shape of the typed summary directly rather
than pinning these derived counts; the refusal cases exercise duplicate ids,
duplicate outputs, unknown owners, malformed outputs and unknown statuses, and a
scratch case accepts registry-declared output roots outside
`Element/`/`Target/`/`Documentation/` plus an allowlisted duplicate.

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
`NODES` constant, with the file node as the root parent.
[`Exchange`][Exchange] 🔁 adds its dialect/export catalog under
`Land/Element/Exchange/Catalog` (dialects, operations and exports with their
attributes), the Store family catalog under `Land/Substrate/Store/Catalog` from
`Store::Foundation::Contracts::Family::All::Fn()`, and the `Land/Self` node. The atlas is
derived from the current tree on every call and refuses duplicate ids or missing
parents. `Test/Atlas/` checks the tree, [`Exchange`][Exchange] 🔁's
self-representation, the catalog and semantic nodes, and the generated atlas
checks.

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
Export|<Composite::Vocabulary::Export::Export::ExportExport text>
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
writes proposals and readings to `Store::Interface::Exchange::Proposal` and
`Store::Interface::Exchange::Reading`.

---

## CLI Entry Points 💻

`CLI::Root::CLIRootRow` is the clap root parser named [`Exchange`][Exchange] 🔁
with one optional subcommand. `CLI::Verb::CLIVerbEnum` is the closed verb set;
every spelling is PascalCase and a lowercase spelling is refused. `CLI::Run::Fn`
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

- Land has 17 Elements. [`Rest`][Rest] ⛱️ owns the compiled VS Code tree; there
  is no Output Element.
- Telemetry is OTLP-only and dev-opt-in; span timestamps are Unix-epoch
  nanoseconds. [`Exchange`][Exchange] 🔁 carries no telemetry code.
- Builds select a shell variant through `Maintain Build --Variant <name>` or a
  profile through `Maintain Build --Profile <name>`; each Element keeps its own
  build/smoke scripts (`prepublishOnly.sh`, and `Run.sh` where present), and
  [`Exchange`][Exchange] 🔁 carries none.
- The [`Vine`][Vine] 🌿 gRPC contract is loopback-only, token-authenticated and
  optionally TLS-wrapped; [`Exchange`][Exchange] 🔁 does not link
  [`Vine`][Vine] 🌿.

---

## Related Documentation 📖

- [DeepDive.md][DeepDive] - module contracts, data shapes and gates.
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
[Water]: https://github.com/CodeEditorLand/Water
[Architecture]:
	https://github.com/CodeEditorLand/Exchange/blob/Current/Documentation/GitHub/Architecture.md
[DeepDive]:
	https://github.com/CodeEditorLand/Exchange/blob/Current/Documentation/GitHub/DeepDive.md
[README]:
	https://github.com/CodeEditorLand/Exchange/blob/Current/Documentation/GitHub/README.md
[ElementREADME]:
	https://github.com/CodeEditorLand/Exchange/blob/Current/README.md
[LandREADME]: https://github.com/CodeEditorLand/Land/blob/Current/README.md
