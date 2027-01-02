# [**Exchange**][Exchange] 🔁

**Plane / Owner** - [`Exchange`][Exchange] 🔁 plane, owner
[`Exchange`][Exchange] 🔁: owns the Element-agnostic export declarations, their
resolution and their publication; it reads every Element's
`Configuration/Source/Assembly.rs` as source and never imports another Element's
crate.

> **Every Element declares its Composite assembly in source.
> [`Exchange`][Exchange] 🔁 turns those declarations into one versioned export
> registry and resolves their `Requires` against `Provides`, without making any
> Element depend on another.**

_"One envelope, many dialects."_

---

## Table of Contents 📑

1. [Overview](#overview)
2. [Generation Catalog](#generation-catalog)
3. [Payload Declarations](#payload-declarations)
4. [Key Components](#key-components)
5. [Atlas Nodes](#atlas-nodes)
6. [Proposals and Recurse](#proposals-and-recurse)
7. [Usage](#usage)
8. [Limits](#limits)
9. [Testing](#testing)
10. [Land Contracts](#land-contracts)
11. [Related Documentation](#related-documentation)

---

## Overview 📋

[**Exchange**][Exchange] 🔁 is the Element-agnostic construction/export plane
for the [**Land**][Land] 🏞️ Code Editor. It scans each Element's
`Element_Assembly!` declaration as source with `syn`, projects it into
`Composite::Vocabulary::Export::Export::ExportExport` records under the
Element's `<element>.assembly` dialect, resolves `Requires` against `Provides`,
and writes the records into the shared `Store::Interface::Exchange::Export` family and the
dialects into `Store::Interface::Exchange::Dialect`. [`Exchange`][Exchange] 🔁 never
imports another Element's crate.

Land has 17 Elements; twelve declare an assembly: [`Air`][Air] 🪁,
[`Cache`][Cache] 📦, [`Common`][Common] 🧑🏻‍🏭 (under
`Element/Common/Configuration/Source/Runtime/Assembly.rs`), [`Echo`][Echo] 📣,
[`Exchange`][Exchange] 🔁, [`Grove`][Grove] 🌳, [`Maintain`][Maintain] 💪🏻,
[`Mist`][Mist] 🌫️, [`Mountain`][Mountain] ⛰️, [`Rest`][Rest] ⛱️,
[`SideCar`][SideCar] 🚃 and [`Vine`][Vine] 🌿. [`Cocoon`][Cocoon] 🦋,
[`Sky`][Sky] 🌌, [`Wind`][Wind] 🍃 and [`Worker`][Worker] 🍩 declare no
`Assembly.rs`; their custom dialects are projected as `Composite/Dialect`
operations. [Water][Water] declares neither an assembly nor a custom dialect.

The twelve declarations plus custom dialects project to capability records,
material records (with their assembly exports) and dialect operation records
(with their exports), and name the unresolved requirements from the assemblies
and custom operation payloads across the three host keys `clock`, `filesystem`
and `socket`:

- one `capability` operation per `Provides` key (`Element/Key`);
- one `material` operation per material (`Element/Name`), with the
  `Division/Operation` address and its input/output pair;
- one `<element>.assembly@0.1` dialect per Element, declaring the `capability`
  and `material` operations;
- custom `Export.rs` dialects such as `rest.schema@0.1` and
  `common.contract@0.1` for exports beyond the Assembly capabilities;
- custom `Export.ts` dialects for the TypeScript Elements (`cocoon.ext-host`,
  `sky.workbench`, `wind.ui`, `worker.task`);
- one `Composite/Dialect` operation record per custom dialect operation
  (`Rest/schema`, `Common/contract`, `Sky/channel`, ...), carrying the payload
  declared by its optional `EXPORTS` constant (empty lists where no payload is
  declared);
- the report names every unresolved requirement (`clock`, `filesystem`,
  `socket`) instead of hiding it.

The dialect catalog covers 16 of the 17 Elements: the assembly dialects plus the
custom dialects (`rest.schema`, `common.contract`, `cocoon.ext-host`,
`sky.workbench`, `wind.ui`, `worker.task`); [Water][Water] declares neither.

The same rows are returned in memory by `Exchange::Catalog::Fn`: the derived
counts, one row per Element with its capability and material rows, and one row
per custom dialect with its projected `EXPORTS` payloads. The typed
`Catalog::Model::Summary` rows are the single catalog owner; no JSON artifact is
emitted. `Exchange Catalog --Root <Land>` prints the typed summary and `Summary`
prints the same rows, and
`Test/Exchange/Summary/Catalog/CatalogSummaryReportsElementAndCustomRows.rs`
asserts the row shape and resolved rows rather than pinning derived aggregate
counts.

---

## Generation Catalog 🧬

[`Exchange`][Exchange] 🔁 also owns the derived cross-Element generation
catalog. The pure data tables in [`Maintain`][Maintain] 💪🏻
`Element/Maintain/GeneratorRegistry/Source/` (the `Library.rs` barrel plus the
nameless `Owner`, `Ledger`, `Generator`, `Derivation`, `Artifact`, `Emission`,
`Input` and `CLI` leaves) are the single generator registry (owner rows plus
`ID`/`Owner`/`Producer`/`Source`/`Status`/`Outputs` rows); Maintain publishes them as
`Target/Knowledge.redb#DerivedGenerationRegistry` rows.
[`Exchange`][Exchange] 🔁 reads those typed rows through `Store::Derived`,
requires schema `Land.Generation/1`, validates them against its own assembly and
custom dialect scan and returns the typed `Generation::Model::Summary` in memory
from `Exchange::Generation::Fn` (printed by
`Exchange Generation --Root <Land>`):

- one owner row per registry owner (`name`, `root`, `provides`, the owner's
  scanned `dialects` and its `generators` count), sorted by owner name;
- one generator row per registry row (`id`, `owner`, `producer`, `source`,
  `status`, `outputs`), sorted by generator id;
- counts for owners, generators, outputs, the `Registered`, `Migrated`, `Legacy`
  and `Retired` statuses, and the owner dialects.

The projection covers the registry owners ([`Common`][Common] 🧑🏻‍🏭,
[`Exchange`][Exchange] 🔁 and [`Maintain`][Maintain] 💪🏻), every generator row
and output, the `Registered`/`Migrated`/`Legacy`/`Retired` status counts and the
owner dialects. No JSON artifact is emitted: the typed summary is consumed in
memory and `Test/Exchange/Summary/Generation/` asserts the validation, duplicate
checks and row shape. The validation refuses a duplicate owner or generator id,
an owner whose root is not `Element/<Name>`, is missing or has no scanned
assembly or custom dialect, a generator with an unknown owner or status or a
source outside its owner root, and a malformed output path (not
Land-root-relative, an empty or parent segment, or a malformed `#Section`) or a
duplicate output that the registry `Overlaps` does not allowlist. Output roots
are not allowlisted in Exchange: the registry rows are the single owner of the
output set, and the summary carries the registry's `Overlaps` rows. The registry
stays owned by [`Maintain`][Maintain] 💪🏻: [`Exchange`][Exchange] 🔁 never
imports [`Maintain`][Maintain] 💪🏻 and keeps no second generator list.

---

## Payload Declarations 🧾

Each custom dialect declaration carries its `DIALECT` constant and may add one
`EXPORTS` constant with one record per operation:

```text
operation|inputs|outputs|requires|provides
```

Records are separated by `;`, and each list field is comma-separated (an empty
field is an empty list). A Rust declaration is a string literal:

```rust
pub const DIALECT:&str = "rest.schema@0.1|schema,protocol";
pub const EXPORTS:&str = "schema|rest.request|rest.schema|filesystem|rest-schema;protocol|rest.schema|rest.protocol|filesystem|rest-protocol";
```

A decomposed Rust declaration may instead declare `pub mod DIALECT;` and
`pub mod EXPORTS;`, with `Export/DIALECT.rs` and `Export/EXPORTS.rs` holding the
nameless `pub const Const` string literals.

A TypeScript declaration is a double-quoted string (the value may wrap after
`=`):

```ts
export const DIALECT = "cocoon.ext-host@0.1|protocol,relay,service";
export const EXPORTS =
	"protocol|cocoon.protocol|cocoon.protocol|socket|cocoon-protocol";
```

A decomposed TypeScript declaration may re-export
`export { default as DIALECT } from "./Export/DIALECT.js"` (and the same for
`EXPORTS`); [`Exchange`][Exchange] 🔁 resolves the `.ts` leaf and reads its
default string.

Rules:

- `EXPORTS` is optional; a missing constant or an operation without a record
  projects with empty inputs, outputs, requires and provides.
- A record MUST have exactly five `|` fields. A malformed record, a duplicate
  operation, a duplicate list entry, or an operation outside `DIALECT` is
  refused.
- Tokens are trimmed around fields and commas; whitespace inside a token is
  refused. List entries MUST be non-empty and unique.
- The projected schema is `Composite/Dialect` and the version is the dialect's
  version; payloads declare no separate schema or version.

---

## Key Components 🧩

| Component     | Path                                 | Description                                                                                                                               |
| ------------- | ------------------------------------ | ----------------------------------------------------------------------------------------------------------------------------------------- |
| Library Entry | `Configuration/Source/Library.rs`    | Crate root: declares the modules and the `Version` constant (`CARGO_PKG_VERSION`).                                                        |
| Binary Entry  | `Configuration/Source/Main.rs`       | Binary entry: `Hosted::CLI_Main!(CLI)` parses and dispatches through `CLI::Run::Fn`.                                                      |
| Assembly      | `Configuration/Source/Assembly.rs`   | [`Exchange`][Exchange] 🔁's own Composite assembly: five materials, requires `filesystem`, provides `exchange`.                           |
| Atlas         | `Configuration/Source/Atlas.rs`      | Ingests the tree into the nested `Composite::Structure::Atlas::Atlas::AtlasAtlas` graph.                                                  |
| Checks        | `Configuration/Source/Checks.rs`     | Generates compatibility, conformance and atlas checks from the current codebase in memory.                                                |
| Recurse       | `Configuration/Source/Recurse.rs`    | Reverse-projects a proposal and reads its placement, reuse and conflicts.                                                                 |
| CLI           | `Configuration/Source/CLI/`          | `Root`, `Verb`, `Run` and `Version`; `Run/Inspect/*` read-only verbs and `Run/Artifact/*` artifact verbs.                                 |
| Declare       | `Configuration/Source/Declare.rs`    | Parses one `Element_Assembly!` declaration with `syn`; reads `DIALECT`, `EXPORTS` and `NODES` constants.                                  |
| Dialects      | `Configuration/Source/Dialects.rs`   | Builds the assembly and custom dialect catalog and checks every export.                                                                   |
| Scan          | `Configuration/Source/Scan.rs`       | Finds and parses every Element `Assembly.rs` (standard or `Runtime/Assembly.rs`).                                                         |
| Project       | `Configuration/Source/Project.rs`    | Projects declarations and custom dialect operations into `Composite::Vocabulary::Export::Export::ExportExport` records.                   |
| Resolve       | `Configuration/Source/Resolve.rs`    | Matches `Requires` against `Provides`; reports misses.                                                                                    |
| Publish       | `Configuration/Source/Publish.rs`    | Writes exports, dialects, proposals and readings to the Knowledge store families.                                                         |
| Catalog       | `Configuration/Source/Catalog.rs`    | Builds the typed catalog summary (`Catalog::Model::Summary`) in memory; no JSON artifact is emitted.                                      |
| Generation    | `Configuration/Source/Generation.rs` | Derives the typed generation catalog from the [`Maintain`][Maintain] 💪🏻 registry, validates it against the scan and returns it in memory. |
| Build Script  | `Configuration/Build.rs`             | Emits the package version and build identity through `Identity::Emit::Standard::Fn`.                                                      |
| Manifest      | `Cargo.toml`                         | Package manifest, library/binary targets and seven test targets.                                                                          |
| Tests         | `Test/`                              | Rust test gates: 64 files across seven targets.                                                                                           |
| Proposals     | `Proposal/`                          | Checked-in proposal examples (`Example`, `Family`, `StateMachine`, `Wiring`).                                                             |
| Template      | `Source/Template.rs`                 | Element index-card template scanned by [`Maintain`][Maintain] 💪🏻's `Grammar::Template!`.                                                  |

---

## Atlas Nodes 🗺️

An Element may add `AtlasNodes.rs` or `AtlasNodes.ts` with a `NODES` string of
`Composite::Structure::Atlas::Node::Struct::Text` lines
(`id|kind|parent|k=v,...`). [`Exchange`][Exchange] 🔁 scans each node file into
the Atlas and the root's parent is the source file node, so semantic nodes
connect to source. [`Rest`][Rest] ⛱️'s Watch machine
(`Element/Rest/Configuration/Source/CLI/Run/Build/Watch/Model/AtlasNodes.rs`)
and [`Mountain`][Mountain] ⛰️'s Wiring graph
(`Element/Mountain/Configuration/Source/AtlasNodes.rs`) carry node files
cross-checked by their own tests. Store families and [`Exchange`][Exchange] 🔁's
dialect/export catalog are generated directly from
`Store::Foundation::Contracts::Family::All::Fn()` and the catalog, so they have no
node-file copy.

The atlas walks `Element`, `Substrate`, `Container`, `Documentation`, `Model`,
`Require`, `Script` and `Generated`, skipping hidden directories and `Target`,
`target`, `node_modules`, `Dependency`, `.git`, `.turbo`, `.cargo`, `dist`,
`build`, `out`, `obj` and `vendor`. A Rust or TypeScript parse failure keeps the
file node and skips its declarations.

---

## Proposals and Recurse ↩️

A proposal file describes a feature idea in the same vocabulary:

```text
Proposal|<id>|<owner>|<title>
Intent|<what the idea is for>
Dialect|<name>@<version>|<ops>
Export|<Composite::Vocabulary::Export::Export::ExportExport text>
Node|<Composite::Structure::Atlas::Node::Struct text>
Constraint|<free-form constraint>
```

`Exchange Recurse` projects proposals backwards against the current dialect
catalog, projected exports, Store families and Element Atlas nodes. With
`--Proposal <file>` it reads one file; without it, it reads every
`Proposal/*.proposal`. It prints:

- `Placement`: `keep-local`, `substrate`, `element`, `store-family`,
  `mlir-guard`, `state-machine` or `mlir-component`;
- `Reuse`, `Overlap`, `Conflict`, `Additions`, `Unresolved`, `Impact`;
- `Checks`: the concrete generated checks (`Check|<id>` lines) and a reading
  digest.

The checked-in examples are `Proposal/Example.proposal` (`mlir-guard`),
`Proposal/Family.proposal` (`store-family`), `Proposal/StateMachine.proposal`
(`state-machine`) and `Proposal/Wiring.proposal` (`mlir-component`).
`Exchange Publish` also writes proposals to `Store::Interface::Exchange::Proposal` and
readings to `Store::Interface::Exchange::Reading`. Lifecycle decisions and owner routing
are outside this layer.

---

## Usage 💻

The CLI exposes ten PascalCase verbs; a lowercase spelling is refused.

| Verb         | Behaviour                                                                                                                                                   |
| ------------ | ----------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `Scan`       | List every Element assembly found under the root.                                                                                                           |
| `Project`    | Project every assembly and custom dialect into export records and print the counts.                                                                         |
| `Dialects`   | List every assembly and custom dialect and its operations.                                                                                                  |
| `Atlas`      | Ingest the tree into the nested atlas and print node count, maximum depth and digest.                                                                       |
| `Recurse`    | Reverse-project one proposal (`--Proposal <file>`) or every proposal under the root.                                                                        |
| `Resolve`    | Match `Requires` against `Provides` and print every link and miss.                                                                                          |
| `Publish`    | Scan, project, check and publish dialects, exports, proposals and readings to a Knowledge store (`--Store <file>`, default `<Root>/Target/Knowledge.redb`). |
| `Catalog`    | Print the typed catalog summary.                                                                                                                            |
| `Generation` | Print the typed derived generation catalog.                                                                                                                 |
| `Summary`    | Print the combined counts and unresolved keys.                                                                                                              |

```bash
Exchange Scan --Root <Land>
Exchange Project --Root <Land>
Exchange Dialects --Root <Land>
Exchange Atlas --Root <Land>
Exchange Recurse --Root <Land>
Exchange Recurse --Proposal <file> --Root <Land>
Exchange Resolve --Root <Land>
Exchange Publish --Root <Land> --Store <Knowledge.redb>
Exchange Catalog --Root <Land>
Exchange Generation --Root <Land>
Exchange Summary --Root <Land>
```

A bare [`Exchange`][Exchange] 🔁 invocation runs `Summary`. `--Root` defaults to
the process current directory. `Publish` defaults the store to
`<Root>/Target/Knowledge.redb`. `Catalog` prints the typed catalog summary.
`Generation` prints the typed generation catalog derived from the
[`Maintain`][Maintain] 💪🏻 registry after validating it against the
[`Exchange`][Exchange] 🔁 scan. Every verb prints human-readable lines and no
verb writes a JSON artifact.

---

## Limits 🚧

- Reads each Element's standard
  `Element/<Name>/Configuration/Source/Assembly.rs` (or
  `Element/<Name>/Configuration/Source/Runtime/Assembly.rs`) and its
  `Export.rs`/`Export.ts` declarations (including a `Runtime/` category path)
  plus their decomposed `DIALECT`/`EXPORTS` module leaves.
- Custom dialect operation payloads come from the optional `EXPORTS` constant;
  operations without a record project with empty
  inputs/outputs/requires/provides, and there is no per-operation schema or
  version.
- The TypeScript payload parser accepts only double-quoted
  `export const EXPORTS = "..."` constants (the value may wrap after `=`) or a
  `default as EXPORTS` re-export whose leaf holds a double-quoted default string
  (no template literals or escapes).
- [`Cocoon`][Cocoon] 🦋, [`Sky`][Sky] 🌌, [`Wind`][Wind] 🍃 and
  [`Worker`][Worker] 🍩 have no `Assembly.rs`; their custom dialects are
  projected as `Composite/Dialect` operations, with no Assembly-derived
  capabilities or materials.
- `Atlas` is structural plus declaration-level; its semantic layers are the
  [`Exchange`][Exchange] 🔁 dialect/export catalog, Store families, and Element
  Atlas node files ([`Rest`][Rest] ⛱️'s Watch machine and
  [`Mountain`][Mountain] ⛰️'s Wiring graph). A Rust/TS parse failure keeps the
  file node and skips its declarations.
- The resolver treats every provided key as a global capability; versioned
  compatibility and host-level providers are outside this layer.
- `Recurse` reads catalogs, exports, Store families and Element Atlas nodes, not
  the full file/declaration Atlas. `Publish` persists proposals to
  `Store::Interface::Exchange::Proposal` and readings to `Store::Interface::Exchange::Reading`;
  decisions, lifecycle and owner routing are outside this layer.
- `Generation` reads only `Target/Knowledge.redb#DerivedGenerationRegistry` and
  checks output path structure without a parallel root allowlist and without
  requiring build-time `Target/` outputs to exist; [`Maintain`][Maintain] 💪🏻
  owns findings, the splice allowlist and generator discovery.
- The CLI prints human-readable lines; `Catalog` and `Generation` print the
  typed summaries and no verb emits JSON.

---

## Testing 🧪

```bash
cargo test -p Exchange --offline
```

`Test/Exchange/Summary/Catalog/CatalogSummaryReportsElementAndCustomRows.rs`
asserts the typed `Catalog::Fn` row shape and resolved rows directly. After
changing an assembly, a custom dialect or a requirement edge, update the row
assertions there together with this README.

`Test/Exchange/Summary/Generation/` asserts the typed `Generation::Fn`
validation, duplicate rejection, allowlisted overlap and row shape directly.
After changing the [`Maintain`][Maintain] 💪🏻 generation registry, update the row
assertions there together with this README.

The suite has 64 test files across seven targets (`Assembly`, `CLI`,
[`Exchange`][Exchange] 🔁, `GeneratedChecks`, `Atlas`, `Recurse` and
`Proposals`). `Test/GeneratedChecks/` covers four compatibility checks per
dialect and one conformance check per export; `Test/Atlas/` covers the atlas
checks.

---

## Land Contracts 🌐

- Land has 17 Elements. [`Rest`][Rest] ⛱️ owns the compiled VS Code tree; there
  is no Output Element. [`Exchange`][Exchange] 🔁 does not touch the compiled
  tree.
- Telemetry is OTLP-only and dev-opt-in; span timestamps are Unix-epoch
  nanoseconds. [`Exchange`][Exchange] 🔁 carries no telemetry code.
- Builds select a shell variant through `Maintain Build --Variant <name>` or a
  profile through `Maintain Build --Profile <name>`. Each Element keeps its own
  build/smoke scripts (`prepublishOnly.sh`, and `Run.sh` where present);
  [`Exchange`][Exchange] 🔁 carries none, and its build script is
  `Configuration/Build.rs`.
- The [`Vine`][Vine] 🌿 gRPC contract is loopback-only, token-authenticated and
  optionally TLS-wrapped; [`Exchange`][Exchange] 🔁 does not link
  [`Vine`][Vine] 🌿.

---

## Related Documentation 📖

- [Architecture.md](Documentation/GitHub/Architecture.md) - layer map,
  scan-to-publish flow and the generation catalog.
- [DeepDive.md](Documentation/GitHub/DeepDive.md) - module contracts, data
  shapes and gates.
- [README.md](../../README.md) - Land overview and Element index.
- [`Maintain`][Maintain] 💪🏻 - generation registry owner.
- [`Rest`][Rest] ⛱️ - compiled VS Code tree owner.

---

**Project Maintainers:** Source Open
([Source/Open@Editor.Land](mailto:Source/Open@Editor.Land)) |
[GitHub Repository](https://github.com/CodeEditorLand/Exchange) |
[Report an Issue](https://github.com/CodeEditorLand/Exchange/issues)

---

## Reference Links 🔗

[Air]: https://github.com/CodeEditorLand/Air
[Cache]: https://github.com/CodeEditorLand/Cache
[Cocoon]: https://github.com/CodeEditorLand/Cocoon
[Common]: https://github.com/CodeEditorLand/Common
[Echo]: https://github.com/CodeEditorLand/Echo
[Editor]: https://github.com/DependencyCodeEditorLand/Editor
[Exchange]: https://github.com/CodeEditorLand/Exchange
[Grove]: https://github.com/CodeEditorLand/Grove
[Land]: https://github.com/CodeEditorLand/Land
[Maintain]: https://github.com/CodeEditorLand/Maintain
[Mist]: https://github.com/CodeEditorLand/Mist
[Mountain]: https://github.com/CodeEditorLand/Mountain
[Rest]: https://github.com/CodeEditorLand/Rest
[SideCar]: https://github.com/CodeEditorLand/SideCar
[Sky]: https://github.com/CodeEditorLand/Sky
[Vine]: https://github.com/CodeEditorLand/Vine
[Water]: https://github.com/CodeEditorLand/Water
[Wind]: https://github.com/CodeEditorLand/Wind
[Worker]: https://github.com/CodeEditorLand/Worker
